package br.com.codesolver.fpa;

import jakarta.ws.rs.Consumes;
import jakarta.ws.rs.DefaultValue;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.PUT;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.PathParam;
import jakarta.ws.rs.Produces;
import jakarta.ws.rs.QueryParam;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.keycloak.models.KeycloakSession;
import org.keycloak.models.RealmModel;
import org.keycloak.models.UserModel;
import org.keycloak.models.utils.KeycloakModelUtils;
import org.keycloak.services.managers.AppAuthManager;

@Produces(MediaType.APPLICATION_JSON)
public final class UsersResource {
    private static final String USERS = "users";
    private static final String ADMINISTRATORS = "administrators";
    private final KeycloakSession session;
    private final RealmModel realm;
    private final AppAuthManager.AuthResult auth;

    UsersResource(KeycloakSession session, AppAuthManager.AuthResult auth) {
        this.session = session;
        this.realm = session.getContext().getRealm();
        this.auth = auth;
    }

    // A previously issued access token may still contain a revoked role.
    private boolean authorized() {
        if (auth == null || !Set.of("fpa-client", "fpa-server").contains(auth.getClient().getClientId())) {
            return false;
        }
        var access = auth.getToken().getRealmAccess();
        var role = realm.getRole("administrator");
        return access != null && access.isUserInRole("administrator") && role != null
                && auth.getUser().isEnabled() && auth.getUser().hasRole(role);
    }

    private Response denied() {
        return Response.status(auth == null ? 401 : 403).build();
    }

    @GET
    @Path("administrator")
    public Response administrator() {
        return authorized() ? Response.noContent().build() : denied();
    }

    public record Member(String id, String username, String name, String email,
                         List<String> groups, boolean self, boolean administrator) {}

    public record Directory(int records, List<Member> items) {}

    private Member member(UserModel user) {
        var name = String.join(" ", user.getFirstName() == null ? "" : user.getFirstName(),
                user.getLastName() == null ? "" : user.getLastName()).trim();
        var groups = user.getGroupsStream().map(group -> group.getName()).sorted().toList();
        return new Member(user.getId(), user.getUsername(), name, user.getEmail(), groups,
                user.getId().equals(auth.getUser().getId()), user.hasRole(realm.getRole("administrator")));
    }

    @GET
    public Response list(@QueryParam("first") @DefaultValue("0") int first,
                         @QueryParam("size") @DefaultValue("10") int size,
                         @QueryParam("search") String search) {
        if (!authorized()) return denied();
        if (first < 0 || size < 1 || size > 50) return Response.status(400).build();

        var filters = search == null || search.isBlank()
                ? Map.<String, String>of() : Map.of(UserModel.SEARCH, search.trim());
        var users = session.users();
        var records = users.getUsersCount(realm, filters);
        try (var stream = users.searchForUserStream(realm, filters, first, size)) {
            return Response.ok(new Directory(records, stream.map(this::member).toList())).build();
        }
    }

    public record GroupChange(String group) {}

    @PUT
    @Path("{id}/group")
    @Consumes(MediaType.APPLICATION_JSON)
    public Response change(@PathParam("id") String id, GroupChange input) {
        if (!authorized()) return denied();
        if (input == null || !(USERS.equals(input.group()) || ADMINISTRATORS.equals(input.group()))) {
            return Response.status(400).build();
        }
        if (auth.getUser().getId().equals(id)) return Response.status(403).build();
        var target = session.users().getUserById(realm, id);
        if (target == null || target.getServiceAccountClientLink() != null) {
            return Response.status(404).build();
        }

        var promote = ADMINISTRATORS.equals(input.group());
        var destination = KeycloakModelUtils.findGroupByPath(session, realm, "/" + input.group());
        var previous = KeycloakModelUtils.findGroupByPath(session, realm, "/" + (promote ? USERS : ADMINISTRATORS));
        if (destination == null || previous == null || realm.getRole("user") == null) {
            return Response.status(409).build();
        }

        if (!target.isMemberOf(destination)) target.joinGroup(destination);
        if (target.isMemberOf(previous)) target.leaveGroup(previous);
        // Keep unrelated memberships and reject conflicting direct or inherited grants.
        if (!target.isMemberOf(destination) || target.isMemberOf(previous)
                || target.hasRole(realm.getRole("administrator")) != promote
                || target.hasRole(realm.getRole("user")) == promote) {
            session.getTransactionManager().setRollbackOnly();
            return Response.status(409).build();
        }
        return Response.ok(member(target)).build();
    }
}
