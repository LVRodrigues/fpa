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

async fn fixture() -> Result<(Client, String)> {
    let token = tokens::request_token(USERNAME, PASSWORD, Tenant::TENANT_DEFAULT).await?;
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
async fn development_to_enhancement() -> Result<()> {
    let (client, url) = fixture().await?;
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
    let (client, frontier) = fixture().await?;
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
