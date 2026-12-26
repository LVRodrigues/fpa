package br.com.codesolver.fpa;

import jakarta.ws.rs.Consumes;
import jakarta.ws.rs.POST;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import jakarta.ws.rs.ext.Provider;
import java.util.Set;
import org.keycloak.events.EventBuilder;
import org.keycloak.events.EventType;
import org.keycloak.models.KeycloakSession;
import org.keycloak.models.ModelException;
import org.keycloak.models.UserCredentialModel;
import org.keycloak.services.managers.AppAuthManager;
import org.keycloak.services.managers.BruteForceProtector;

@Provider
public final class PasswordResource {
    private final KeycloakSession session;

    PasswordResource(KeycloakSession session) {
        this.session = session;
    }

    public static final class PasswordChange {
        public String current_password;
        public String new_password;
    }

    @Path("users")
    public UsersResource users() {
        return new UsersResource(session, authenticate());
    }

    private AppAuthManager.AuthResult authenticate() {
        return new AppAuthManager.BearerTokenAuthenticator(session)
                .setAudience("account")
                .authenticate();
    }

    @POST
    @Path("password")
    @Consumes(MediaType.APPLICATION_JSON)
    public Response change(PasswordChange input) {
        var auth = authenticate();
        if (auth == null) {
            return Response.status(401).build();
        }
        var access = auth.getToken().getResourceAccess("account");
        if (access == null || !access.isUserInRole("manage-account")
                || !Set.of("fpa-client", "fpa-server").contains(auth.getClient().getClientId())) {
            return Response.status(403).build();
        }
        if (input == null || input.current_password == null || input.current_password.isEmpty()
                || input.new_password == null || input.new_password.isBlank()
                || input.current_password.equals(input.new_password)) {
            return Response.status(422).build();
        }

        var context = session.getContext();
        var realm = context.getRealm();
        var user = auth.getUser();
        var credentials = user.credentialManager();
        var protector = session.getProvider(BruteForceProtector.class);
        if (!user.isEnabled() || !credentials.isConfiguredFor(UserCredentialModel.PASSWORD)
                || (realm.isBruteForceProtected() && (protector.isTemporarilyDisabled(session, realm, user)
                || protector.isPermanentlyLockedOut(session, realm, user)))) {
            return Response.status(403).build();
        }

        var event = new EventBuilder(realm, session).event(EventType.UPDATE_CREDENTIAL)
                .client(auth.getClient()).user(user).session(auth.getSession())
                .detail("credential_type", UserCredentialModel.PASSWORD);
        if (!credentials.isValid(UserCredentialModel.password(input.current_password))) {
            if (realm.isBruteForceProtected()) {
                protector.failedLogin(realm, user, context.getConnection(), context.getUri(),
                        Set.of(UserCredentialModel.PASSWORD));
            }
            event.error("invalid_user_credentials");
            return Response.status(400).build();
        }

        try {
            if (!credentials.updateCredential(UserCredentialModel.password(input.new_password))) {
                event.error("credential_update_failed");
                return Response.status(403).build();
            }
        } catch (ModelException ex) {
            event.error("password_rejected");
            return Response.status(422).build();
        }
        event.success();
        return Response.noContent().build();
    }
}
