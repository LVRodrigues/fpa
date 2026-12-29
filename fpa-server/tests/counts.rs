mod shared;

use anyhow::{ensure, Result};
use reqwest::{Client, RequestBuilder, StatusCode};
use serde_json::{json, Value};
use shared::{
    selects,
    tokens::{self, Tenant},
    PASSWORD, URL, USERNAME,
};
use uuid::Uuid;

async fn response(request: RequestBuilder, status: StatusCode) -> Result<Value> {
    let reply = request.send().await?;
    ensure!(
        reply.status() == status,
        "{} returned {}, expected {status}: {}",
        reply.url().clone(),
        reply.status(),
        reply.text().await?
    );
    Ok(reply.json().await?)
}

fn id(count: &Value) -> Result<Uuid> {
    Ok(serde_json::from_value(count["count_id"].clone())?)
}

fn development() -> Value {
    json!({
        "name": "Delivery",
        "stage": "Design",
        "count_type": "development",
        "use_adjustment_factors": false,
        "use_empirical_factors": false
    })
}
async fn invalid(request: RequestBuilder, code: &str) -> Result<()> {
    let error = response(request, StatusCode::NOT_ACCEPTABLE).await?;
    ensure!(error["error"] == code, "Expected {code}, received {error}");
    Ok(())
}
async fn lifecycle(client: &Client, frontier: &str) -> Result<()> {
    let counts = format!("{frontier}/counts");
    let mut input = development();
    let draft = response(client.post(&counts).json(&input), StatusCode::CREATED).await?;
    let delivery = format!("{counts}/{}", id(&draft)?);
    ensure!(draft["closed_at"] == Value::Null && draft["result"] == Value::Null);

    input["name"] = json!("  Release 1  ");
    let updated = response(client.put(&delivery).json(&input), StatusCode::OK).await?;
    ensure!(updated["name"] == "Release 1");
    ensure!(response(client.get(&delivery), StatusCode::OK).await? == updated);

    let function = json!({"ALI": {
        "name": "Customers",
        "rlrs": [{"name": "Customer", "ders": [{"name": "Name"}]}]
    }});
    response(
        client
            .post(format!("{frontier}/functions?count={}", id(&draft)?))
            .json(&function),
        StatusCode::CREATED,
    )
    .await?;

    let finalize = format!("{delivery}/finalize");
    let closed = response(client.post(&finalize), StatusCode::OK).await?;
    ensure!(closed["closed_at"].is_string());
    ensure!(
        closed["result"]["unadjusted"] == 7,
        "Unexpected result: {closed}"
    );
    ensure!(response(client.post(&finalize), StatusCode::OK).await? == closed);
    let error = response(client.put(&delivery).json(&input), StatusCode::CONFLICT).await?;
    ensure!(error["error"] == "COUNT_CLOSED");

    let functions = format!("{frontier}/functions?count={}", id(&draft)?);
    let error = response(client.post(functions).json(&function), StatusCode::CONFLICT).await?;
    ensure!(error["error"] == "COUNT_CLOSED");
    invalid(
        client.post(format!("{delivery}/reconcile")),
        "COUNT_METADATA_INVALID",
    )
    .await?;
    ensure!(response(client.get(&delivery), StatusCode::OK).await? == closed);

    // Finalization itself must generate the application before the explicit request.
    let generated = response(client.get(&counts), StatusCode::OK).await?;
    let application = response(
        client.post(format!("{delivery}/application")),
        StatusCode::OK,
    )
    .await?;
    ensure!(generated
        .as_array()
        .is_some_and(|items| items.contains(&application)));
    let inventory = format!("{counts}/{}", id(&application)?);
    invalid(
        client.post(format!("{inventory}/application")),
        "COUNT_METADATA_INVALID",
    )
    .await?;
    let error = response(client.put(&inventory).json(&input), StatusCode::CONFLICT).await?;
    ensure!(error["error"] == "COUNT_CLOSED");
    ensure!(application["count_type"] == "application");
    ensure!(application["generated_application"] == true);
    ensure!(application["source_count"] == id(&draft)?.to_string());
    ensure!(application["result"]["unadjusted"] == 7);
    let list = response(client.get(&counts), StatusCode::OK).await?;
    let items = list
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Expected count list"))?;
    ensure!(items.contains(&closed) && items.contains(&application));
    ensure!(
        items
            .iter()
            .filter(|item| item["source_count"] == draft["count_id"])
            .count()
            == 1
    );

    input["count_type"] = json!("enhancement");
    input["name"] = json!("Release 2");
    let error = response(
        client.post(&counts).json(&input),
        StatusCode::NOT_ACCEPTABLE,
    )
    .await?;
    ensure!(error["error"] == "COUNT_BASELINE_REQUIRED");
    input["source_count"] = json!(id(&closed)?);
    invalid(client.post(&counts).json(&input), "COUNT_BASELINE_REQUIRED").await?;
    ensure!(response(client.get(&counts), StatusCode::OK).await? == list);
    input["source_count"] = json!(id(&application)?);
    let enhancement = response(client.post(&counts).json(&input), StatusCode::CREATED).await?;
    let url = format!("{counts}/{}", id(&enhancement)?);
    let reconcile = format!("{url}/reconcile");
    let error = response(client.post(&reconcile), StatusCode::NOT_ACCEPTABLE).await?;
    ensure!(error["error"] == "COUNT_METADATA_INVALID");

    let finalized = response(client.post(format!("{url}/finalize")), StatusCode::OK).await?;
    // An unchanged baseline contributes no enhancement points.
    ensure!(
        finalized["result"]["unadjusted"] == 0,
        "Unexpected result: {finalized}"
    );
    ensure!(response(client.post(&reconcile), StatusCode::OK).await? == finalized);
    ensure!(response(client.get(&url), StatusCode::OK).await? == finalized);

    verify_addition(client, frontier, &application, input, function).await
}

async fn verify_addition(
    client: &Client,
    frontier: &str,
    application: &Value,
    mut input: Value,
    function: Value,
) -> Result<()> {
    let counts = format!("{frontier}/counts");
    let inventory = format!("{counts}/{}", id(application)?);
    // A second enhancement adds one low-complexity ALI to the original inventory.
    input["name"] = json!("Release 3");
    let next = response(client.post(&counts).json(&input), StatusCode::CREATED).await?;
    let next_url = format!("{counts}/{}", id(&next)?);
    let mut addition = function;
    addition["ALI"]["name"] = json!("Orders");
    let added = response(
        client
            .post(format!("{frontier}/functions?count={}", id(&next)?))
            .json(&addition),
        StatusCode::CREATED,
    )
    .await?;
    ensure!(added["ALI"]["count_action"] == "added");
    // An application only accepts regular functions.
    input["count_type"] = json!("application");
    invalid(client.put(&next_url).json(&input), "COUNT_SCOPE_INVALID").await?;
    ensure!(response(client.get(&next_url), StatusCode::OK).await? == next);

    let measured = response(client.post(format!("{next_url}/finalize")), StatusCode::OK).await?;
    ensure!(
        measured["result"]["unadjusted"] == 7,
        "Unexpected measurement: {measured}"
    );
    let breakdown = &measured["result"]["breakdown"];
    ensure!(
        breakdown["baselineBefore"] == 7 && breakdown["baselineAfter"] == 14,
        "Unexpected breakdown: {breakdown}"
    );
    let derived = response(
        client.post(format!("{next_url}/application")),
        StatusCode::OK,
    )
    .await?;
    ensure!(derived["result"]["unadjusted"] == 14);
    ensure!(derived["source_count"] == next["count_id"]);
    ensure!(response(client.get(&inventory), StatusCode::OK).await? == *application);
    Ok(())
}

async fn fixture(tenant: Tenant) -> Result<(Client, String)> {
    let token = tokens::request_token("admin", PASSWORD, tenant).await?;
    let project = selects::project(&token).await?;
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        format!("Bearer {token}").parse()?,
    );
    let client = Client::builder().default_headers(headers).build()?;
    let frontiers = format!("{URL}/{project}/frontiers");
    let created = response(
        client
            .post(&frontiers)
            .json(&json!({"name": format!("Counts {}", Uuid::new_v4())})),
        StatusCode::CREATED,
    )
    .await?;
    let frontier: Uuid = serde_json::from_value(created["frontier"].clone())?;
    let url = format!("{frontiers}/{frontier}");
    Ok((client, url))
}

#[tokio::test]
async fn members_can_edit_but_cannot_create_or_finalize_counts_or_manage_frontiers() -> Result<()> {
    let (admin, frontier) = fixture(Tenant::TENANT_01).await?;
    let token = tokens::request_token(USERNAME, PASSWORD, Tenant::TENANT_01).await?;
    let member = Client::new();
    let frontiers = frontier.rsplit_once('/').unwrap().0;
    let counts = format!("{frontier}/counts");
    let draft = response(
        admin.post(&counts).json(&development()),
        StatusCode::CREATED,
    )
    .await?;
    let url = format!("{counts}/{}", id(&draft)?);
    for request in [
        member.post(frontiers).json(&json!({"name": "Denied"})),
        member.delete(&frontier),
        member.post(&counts).json(&development()),
        member.post(format!("{url}/finalize")),
    ] {
        let error = response(request.bearer_auth(&token), StatusCode::FORBIDDEN).await?;
        ensure!(error["error"] == "AUTHORIZATION");
    }
    response(
        member
            .put(&frontier)
            .bearer_auth(&token)
            .json(&json!({"name": format!("Edited {}", Uuid::new_v4())})),
        StatusCode::OK,
    )
    .await?;
    let mut input = development();
    input["name"] = json!("Edited count");
    let updated = response(
        member.put(&url).bearer_auth(&token).json(&input),
        StatusCode::OK,
    )
    .await?;
    ensure!(updated["name"] == "Edited count" && updated["closed_at"].is_null());
    response(admin.post(format!("{url}/finalize")), StatusCode::OK).await?;
    let baseline = response(
        member
            .post(format!("{url}/application"))
            .bearer_auth(&token),
        StatusCode::OK,
    )
    .await?;
    ensure!(baseline["generated_application"] == true);
    Ok(())
}

#[tokio::test]
async fn development_to_enhancement() -> Result<()> {
    let (client, url) = fixture(Tenant::TENANT_DEFAULT).await?;
    lifecycle(&client, &url).await?;

    // Finalized counts protect the frontier from deletion. Use a disposable database.
    let deletion = client.delete(&url).send().await?;
    ensure!(
        deletion.status() == StatusCode::PRECONDITION_FAILED,
        "Expected deletion protection for {url}: {}",
        deletion.status()
    );
    Ok(())
}

#[tokio::test]
async fn draft_transitions_require_a_valid_source() -> Result<()> {
    let (client, frontier) = fixture(Tenant::TENANT_DEFAULT).await?;
    let counts = format!("{frontier}/counts");
    let mut input = development();
    let draft = response(client.post(&counts).json(&input), StatusCode::CREATED).await?;
    let url = format!("{counts}/{}", id(&draft)?);
    let before = response(client.get(&counts), StatusCode::OK).await?;
    for action in ["application", "reconcile"] {
        invalid(
            client.post(format!("{url}/{action}")),
            "COUNT_METADATA_INVALID",
        )
        .await?;
    }
    input["name"] = json!("   ");
    invalid(client.put(&url).json(&input), "COUNT_METADATA_INVALID").await?;
    input["name"] = json!("Inventory");
    input["count_type"] = json!("enhancement");
    invalid(client.put(&url).json(&input), "COUNT_BASELINE_REQUIRED").await?;
    ensure!(response(client.get(&counts), StatusCode::OK).await? == before);

    input["count_type"] = json!("application");
    let inventory = response(client.put(&url).json(&input), StatusCode::OK).await?;
    ensure!(inventory["count_type"] == "application" && inventory["closed_at"].is_null());
    input["source_count"] = json!(id(&inventory)?);
    invalid(client.post(&counts).json(&input), "COUNT_METADATA_INVALID").await?;
    input["count_type"] = json!("enhancement");
    invalid(client.post(&counts).json(&input), "COUNT_BASELINE_REQUIRED").await?;

    let closed = response(client.post(format!("{url}/finalize")), StatusCode::OK).await?;
    ensure!(closed["closed_at"].is_string() && closed["generated_application"] == false);
    let after = response(client.get(&counts), StatusCode::OK).await?;
    let before: Vec<Value> = serde_json::from_value(before)?;
    let after: Vec<Value> = serde_json::from_value(after)?;
    ensure!(after.len() == before.len() && after.contains(&closed));
    let enhancement = response(client.post(&counts).json(&input), StatusCode::CREATED).await?;
    ensure!(enhancement["source_count"] == inventory["count_id"]);
    ensure!(enhancement["closed_at"].is_null());
    Ok(())
}

async fn missing(request: RequestBuilder) -> Result<()> {
    let error = response(request, StatusCode::NOT_FOUND).await?;
    ensure!(error["error"] == "NOT_FOUND", "Unexpected error: {error}");
    Ok(())
}

async fn inaccessible_count(client: &Client, url: &str) -> Result<()> {
    missing(client.get(url)).await?;
    missing(client.put(url).json(&development())).await?;
    for action in ["finalize", "application", "reconcile"] {
        missing(client.post(format!("{url}/{action}"))).await?;
    }
    Ok(())
}

async fn remove_draft_frontier(client: &Client, frontier: &str) -> Result<()> {
    let reply = client.delete(frontier).send().await?;
    ensure!(
        reply.status() == StatusCode::NO_CONTENT,
        "Cleanup failed for {frontier}: {}",
        reply.status()
    );
    Ok(())
}

#[tokio::test]
async fn counts_are_private_to_their_tenant() -> Result<()> {
    let (owner, first) = fixture(Tenant::TENANT_01).await?;
    let (other, second) = fixture(Tenant::TENANT_02).await?;
    for (client, local, outsider, remote) in [
        (&owner, &first, &other, &second),
        (&other, &second, &owner, &first),
    ] {
        let counts = format!("{local}/counts");
        let draft = response(
            client.post(&counts).json(&development()),
            StatusCode::CREATED,
        )
        .await?;
        let count = id(&draft)?;
        let before = response(client.get(&counts), StatusCode::OK).await?;
        missing(outsider.get(&counts)).await?;
        missing(outsider.post(&counts).json(&development())).await?;
        inaccessible_count(outsider, &format!("{counts}/{count}")).await?;

        // A foreign identifier must also be invisible inside an accessible frontier.
        let own = format!("{remote}/counts");
        let visible = response(outsider.get(&own), StatusCode::OK).await?;
        inaccessible_count(outsider, &format!("{own}/{count}")).await?;
        let mut copy = development();
        copy["source_count"] = json!(count);
        missing(outsider.post(&own).json(&copy)).await?;
        ensure!(response(outsider.get(&own), StatusCode::OK).await? == visible);
        ensure!(response(client.get(&counts), StatusCode::OK).await? == before);
    }
    remove_draft_frontier(&owner, &first).await?;
    remove_draft_frontier(&other, &second).await
}

#[tokio::test]
async fn missing_frontier_count_and_source_return_not_found() -> Result<()> {
    let (client, frontier) = fixture(Tenant::TENANT_DEFAULT).await?;
    let counts = format!("{frontier}/counts");
    let before = response(client.get(&counts), StatusCode::OK).await?;
    let absent = Uuid::new_v4();
    let parent = frontier.rsplit_once('/').unwrap().0;
    let missing_counts = format!("{parent}/{absent}/counts");
    missing(client.get(&missing_counts)).await?;
    missing(client.post(&missing_counts).json(&development())).await?;
    inaccessible_count(&client, &format!("{counts}/{absent}")).await?;
    let mut input = development();
    input["source_count"] = json!(absent);
    missing(client.post(&counts).json(&input)).await?;
    ensure!(response(client.get(&counts), StatusCode::OK).await? == before);
    remove_draft_frontier(&client, &frontier).await
}

#[tokio::test]
async fn invalid_inputs_do_not_create_or_modify_counts() -> Result<()> {
    let (client, frontier) = fixture(Tenant::TENANT_DEFAULT).await?;
    let counts = format!("{frontier}/counts");
    let draft = response(
        client.post(&counts).json(&development()),
        StatusCode::CREATED,
    )
    .await?;
    let url = format!("{counts}/{}", id(&draft)?);
    let before = response(client.get(&counts), StatusCode::OK).await?;
    for (key, value) in [
        ("name", "  ".to_owned()),
        ("name", "á".repeat(256)),
        ("stage", "x".repeat(256)),
    ] {
        let mut input = development();
        input[key] = json!(value);
        invalid(client.post(&counts).json(&input), "COUNT_METADATA_INVALID").await?;
        invalid(client.put(&url).json(&input), "COUNT_METADATA_INVALID").await?;
    }
    for (key, value) in [
        ("count_type", json!("unknown")),
        ("source_count", json!("invalid")),
        ("use_adjustment_factors", json!("yes")),
    ] {
        let mut input = development();
        input[key] = value;
        for request in [client.post(&counts), client.put(&url)] {
            let reply = request.json(&input).send().await?;
            ensure!(
                reply.status() == StatusCode::UNPROCESSABLE_ENTITY,
                "{key}: {}",
                reply.status()
            );
        }
    }
    ensure!(response(client.get(&counts), StatusCode::OK).await? == before);
    remove_draft_frontier(&client, &frontier).await
}
