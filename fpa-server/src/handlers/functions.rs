use std::{collections::HashSet, sync::Arc};

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, Uri},
    response::IntoResponse,
    Json,
};
use log::{debug, trace};
use reqwest::StatusCode;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseTransaction, EntityTrait, ModelTrait,
    PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::counts::{self, CountQuery};
use crate::model::{
    alrs, ders, frontier_counts, functions_datas, functions_transactions, page, prelude::*, rlrs,
};
use crate::{
    ctx::Context,
    error::{Error, ErrorResponse},
    model::{
        frontiers,
        functions::{self, Model},
        page::Page,
        sea_orm_active_enums::{CountAction, CountType, FunctionType},
    },
    state::AppState,
};

/// Data Element Reference
#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct DER {
    /// Optional logical identifier used to deduplicate transaction DERs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logical_key: Option<String>,
    /// Unique Identifier of the DER.
    pub name: String,
    /// Description of the DER.
    pub description: Option<String>,
}

/// Record Layout Reference
#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct RLR {
    /// Unique Identifier of the RLR.
    pub name: String,
    /// Description of the RLR.
    pub description: Option<String>,
    /// Set of Data Element Reference.
    pub ders: Vec<DER>,
}

/// Internal Logic File Function
#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct FunctionALI {
    /// Unique Identifier of the Function.
    pub id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_function_id: Option<Uuid>,
    /// Name of the Function.
    pub name: String,
    /// Description of the Function.
    pub description: Option<String>,
    pub count_action: CountAction,
    /// Previous valid function-point weight when explicitly marking a function as changed.
    pub previous_points: Option<i32>,
    /// Set of Record Layout Reference.
    pub rlrs: Vec<RLR>,
}

/// Internal Logic File Function for create or update data.
#[derive(Debug, Deserialize, ToSchema, Clone)]
pub struct FunctionALIParam {
    /// Name of the Function.
    pub name: String,
    /// Description of the Function.
    pub description: Option<String>,
    /// Function action. Application accepts regular, development accepts regular, added and conversion, and enhancement accepts all actions.
    pub count_action: Option<CountAction>,
    /// Previous valid function-point weight when explicitly marking a function as changed.
    pub previous_points: Option<i32>,
    /// Set of Record Layout Reference.
    pub rlrs: Vec<RLR>,
}

/// External Interface File Function
#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct FunctionAIE {
    /// Unique Identifier of the Function.
    pub id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_function_id: Option<Uuid>,
    /// Name of the Function.
    pub name: String,
    /// Description of the Function.
    pub description: Option<String>,
    pub count_action: CountAction,
    /// Previous valid function-point weight when explicitly marking a function as changed.
    pub previous_points: Option<i32>,
    /// Set of Record Layout Reference.
    pub rlrs: Vec<RLR>,
}

/// External Interface File Function for create or update data.
#[derive(Debug, Deserialize, ToSchema, Clone)]
pub struct FunctionAIEParam {
    /// Name of the Function.
    pub name: String,
    /// Description of the Function.
    pub description: Option<String>,
    /// Function action. Application accepts regular, development accepts regular, added and conversion, and enhancement accepts all actions.
    pub count_action: Option<CountAction>,
    /// Previous valid function-point weight when explicitly marking a function as changed.
    pub previous_points: Option<i32>,
    /// Set of Record Layout Reference.
    pub rlrs: Vec<RLR>,
}

/// Type of the Function of Data Type.
#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub enum FunctionData {
    /// Internal Logical File.
    ALI(FunctionALI),
    /// External Interface File.
    AIE(FunctionAIE),
}

/// Data Function for association with the Transaction Function.
#[derive(Debug, Deserialize, ToSchema, Clone)]
pub struct ALR {
    /// Unique Identifier of the Data Function.
    pub id: Uuid,
}

/// Selection of a DER from a referenced data function.
#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct ReferencedDER {
    /// Optional case-insensitive logical identifier. The DER name is used when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logical_key: Option<String>,
    pub function: Uuid,
    pub rlr: String,
    pub name: String,
}

/// Detailed transaction DER measurement. When provided, overrides der_count and counts unique logical identifiers.
#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct TransactionDERs {
    /// DERs selected from files referenced by the transaction.
    pub selected: Vec<ReferencedDER>,
    /// DERs specific to the transaction.
    pub specific: Vec<DER>,
}

/// External Input Function.
#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct FunctionEE {
    /// Unique Identifier of the Function.
    pub id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_function_id: Option<Uuid>,
    /// Name of the Function.
    pub name: String,
    /// Description of the Function.
    pub description: Option<String>,
    pub count_action: CountAction,
    /// Previous valid function-point weight when explicitly marking a function as changed.
    pub previous_points: Option<i32>,
    /// Set of Data Functions (ALI and AIE).
    pub alrs: Vec<FunctionData>,
    /// Number of distinct data elements crossing the application boundary.
    pub der_count: Option<i32>,
    /// Individual DERs used by the transaction.
    pub der_details: Option<TransactionDERs>,
}

/// External Input Function for create or update data.
#[derive(Debug, Deserialize, ToSchema)]
pub struct FunctionEEParam {
    /// Name of the Function.
    pub name: String,
    /// Description of the Function.
    pub description: Option<String>,
    /// Function action. Application accepts regular, development accepts regular, added and conversion, and enhancement accepts all actions.
    pub count_action: Option<CountAction>,
    /// Previous valid function-point weight when explicitly marking a function as changed.
    pub previous_points: Option<i32>,
    /// Set of Data Functions (ALI and AIE).
    pub alrs: Vec<ALR>,
    /// Number of distinct data elements crossing the application boundary.
    pub der_count: Option<i32>,
    /// Individual DERs used by the transaction.
    pub der_details: Option<TransactionDERs>,
}

/// External Inquiry Function.
#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct FunctionCE {
    /// Unique Identifier of the Function.
    pub id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_function_id: Option<Uuid>,
    /// Name of the Function.
    pub name: String,
    /// Description of the Function.
    pub description: Option<String>,
    pub count_action: CountAction,
    /// Previous valid function-point weight when explicitly marking a function as changed.
    pub previous_points: Option<i32>,
    /// Set of Data Functions (ALI and AIE).
    pub alrs: Vec<FunctionData>,
    /// Number of distinct data elements crossing the application boundary.
    pub der_count: Option<i32>,
    /// Individual DERs used by the transaction.
    pub der_details: Option<TransactionDERs>,
}

/// External Inquiry Function for create or update data.
#[derive(Debug, Deserialize, ToSchema)]
pub struct FunctionCEParam {
    /// Name of the Function.
    pub name: String,
    /// Description of the Function.
    pub description: Option<String>,
    /// Function action. Application accepts regular, development accepts regular, added and conversion, and enhancement accepts all actions.
    pub count_action: Option<CountAction>,
    /// Previous valid function-point weight when explicitly marking a function as changed.
    pub previous_points: Option<i32>,
    /// Set of Data Functions (ALI and AIE).
    pub alrs: Vec<ALR>,
    /// Number of distinct data elements crossing the application boundary.
    pub der_count: Option<i32>,
    /// Individual DERs used by the transaction.
    pub der_details: Option<TransactionDERs>,
}

/// External Output Function.
#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct FunctionSE {
    /// Unique Identifier of the Function.
    pub id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_function_id: Option<Uuid>,
    /// Name of the Function.
    pub name: String,
    /// Description of the Function.
    pub description: Option<String>,
    pub count_action: CountAction,
    /// Previous valid function-point weight when explicitly marking a function as changed.
    pub previous_points: Option<i32>,
    /// Set of Data Functions (ALI and AIE).
    pub alrs: Vec<FunctionData>,
    /// Number of distinct data elements crossing the application boundary.
    pub der_count: Option<i32>,
    /// Individual DERs used by the transaction.
    pub der_details: Option<TransactionDERs>,
}

/// External Output Function for create or update data.
#[derive(Debug, Deserialize, ToSchema)]
pub struct FunctionSEParam {
    /// Name of the Function.
    pub name: String,
    /// Description of the Function.
    pub description: Option<String>,
    /// Function action. Application accepts regular, development accepts regular, added and conversion, and enhancement accepts all actions.
    pub count_action: Option<CountAction>,
    /// Previous valid function-point weight when explicitly marking a function as changed.
    pub previous_points: Option<i32>,
    /// Set of Data Functions (ALI and AIE).
    pub alrs: Vec<ALR>,
    /// Number of distinct data elements crossing the application boundary.
    pub der_count: Option<i32>,
    /// Individual DERs used by the transaction.
    pub der_details: Option<TransactionDERs>,
}

/// Type of the Function.
#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub enum Function {
    /// Internal Logic File Function.
    ALI(FunctionALI),
    /// External Interface File Function.
    AIE(FunctionAIE),
    /// External Input Function.
    EE(FunctionEE),
    /// External Inquiry Function.
    CE(FunctionCE),
    /// External Output Function.
    SE(FunctionSE),
}

/// Type of the Function for create or update data.
#[derive(Debug, Deserialize, ToSchema)]
pub enum FunctionParam {
    /// Internal Logic File Function.
    ALI(FunctionALIParam),
    /// External Interface File Function.
    AIE(FunctionAIEParam),
    /// External Input Function.
    EE(FunctionEEParam),
    /// External Inquiry Function.
    CE(FunctionCEParam),
    /// External Output Function.
    SE(FunctionSEParam),
}

impl FunctionParam {
    fn scope(&self) -> (FunctionType, Option<CountAction>, Option<i32>) {
        match self {
            Self::ALI(v) => (FunctionType::ALI, v.count_action, v.previous_points),
            Self::AIE(v) => (FunctionType::AIE, v.count_action, v.previous_points),
            Self::EE(v) => (FunctionType::EE, v.count_action, v.previous_points),
            Self::CE(v) => (FunctionType::CE, v.count_action, v.previous_points),
            Self::SE(v) => (FunctionType::SE, v.count_action, v.previous_points),
        }
    }
}

fn validate_count_scope(
    count_type: CountType,
    function_type: &FunctionType,
    action: CountAction,
    previous: Option<i32>,
) -> Result<(), Error> {
    if !count_type.accepts(action)
        || match action {
            CountAction::Changed => {
                !previous.is_some_and(|points| function_type.valid_points(points))
            }
            _ => previous.is_some(),
        }
    {
        return Err(Error::CountScopeInvalid);
    }
    Ok(())
}

impl Function {
    pub(crate) fn metadata(&self) -> (Uuid, &str, CountAction, FunctionType) {
        match self {
            Self::ALI(f) => (f.id, &f.name, f.count_action, FunctionType::ALI),
            Self::AIE(f) => (f.id, &f.name, f.count_action, FunctionType::AIE),
            Self::EE(f) => (f.id, &f.name, f.count_action, FunctionType::EE),
            Self::CE(f) => (f.id, &f.name, f.count_action, FunctionType::CE),
            Self::SE(f) => (f.id, &f.name, f.count_action, FunctionType::SE),
        }
    }
}

async fn function_count(
    project: Uuid,
    frontier: Uuid,
    function: Uuid,
    explicit: Option<Uuid>,
    write: bool,
    db: &DatabaseTransaction,
) -> Result<frontier_counts::Model, Error> {
    let count = if explicit.is_some() {
        explicit
    } else {
        Some(
            Functions::find_by_id(function)
                .filter(functions::Column::Frontier.eq(frontier))
                .one(db)
                .await?
                .ok_or(Error::NotFound)?
                .count_id,
        )
    };
    counts::resolve(project, frontier, count, write, db).await
}

pub async fn count_functions(
    count: &frontier_counts::Model,
    db: &DatabaseTransaction,
) -> Result<Vec<Function>, Error> {
    if let Some(snapshot) = &count.frozen_functions {
        return serde_json::from_value(snapshot.clone()).map_err(|_| Error::DatabaseTransaction);
    }
    let records = Functions::find()
        .filter(functions::Column::CountId.eq(count.count_id))
        .order_by_asc(functions::Column::Function)
        .all(db)
        .await?;
    let mut result = Vec::with_capacity(records.len());
    for record in records {
        result.push(translate(record, db).await?);
    }
    super::reconciliation::effective(count, result, db).await
}

async fn validate_alrs(
    count: Uuid,
    references: &[ALR],
    existing: &[Uuid],
    db: &DatabaseTransaction,
) -> Result<(), Error> {
    for reference in references {
        if existing.contains(&reference.id) {
            continue;
        }
        let data = FunctionsDatas::find_by_id(reference.id)
            .one(db)
            .await?
            .ok_or(Error::NotFound)?;
        if data.count_id != count {
            return Err(Error::CountScopeInvalid);
        }
    }
    Ok(())
}

/// Page select params.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct FunctionsParams {
    /// Index of page to select.
    #[param(minimum = 1, maximum = 184467440737095517_u64, default = 1)]
    #[serde(default, deserialize_with = "page::deserialize_page")]
    page: Option<u64>,
    /// Page's size (records).
    #[param(minimum = 1, maximum = 50, default = 10)]
    #[serde(default, deserialize_with = "page::deserialize_page_size")]
    size: Option<u64>,
    /// Filter by name.
    #[param()]
    name: Option<String>,
    /// Filter by Function Type.
    r#type: Option<FunctionType>,
    /// Count to measure. If omitted, selects the latest non-generated count of the frontier.
    count: Option<Uuid>,
}

impl Default for FunctionsParams {
    fn default() -> Self {
        Self {
            page: Some(1),
            size: Some(10),
            name: Some(String::new()),
            r#type: None,
            count: None,
        }
    }
}

impl FunctionsParams {
    pub fn page(&self) -> u64 {
        match self.page {
            Some(v) => v,
            None => 1,
        }
    }

    pub fn size(&self) -> u64 {
        match self.size {
            Some(v) => v,
            None => 10,
        }
    }

    pub fn name(&self) -> Option<String> {
        self.name.clone()
    }

    pub fn r#type(&self) -> Option<FunctionType> {
        self.r#type.clone()
    }
}

/// Search for a set of Functions for a selected Project and Frontier.
#[utoipa::path(
    tag = "Functions",
    get,
    path = "/api/projects/{project}/frontiers/{frontier}/functions",
    operation_id = "listFunctions",
    responses(
        (status = OK, description = "Success", body = Page<Function>),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project not founded.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    params(
        ("project" = Uuid, description = "Project Unique ID."),
        ("frontier" = Uuid, Path, description = "Frontier Unique ID."),
        FunctionsParams,
    ),
    security(("fpa-security" = []))
)]
pub async fn list(
    Path((project, frontier)): Path<(Uuid, Uuid)>,
    params: Query<FunctionsParams>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    debug!(
        "List a set of functions (project: {} - frontier: {} - params: {:?})",
        project, frontier, params
    );

    let mut conditions = Condition::all();
    conditions = conditions.add(frontiers::Column::Project.eq(project));
    conditions = conditions.add(functions::Column::Frontier.eq(frontier));
    if let Some(name) = params.name() {
        conditions = conditions.add(functions::Column::Name.ilike(format!("%{name}%")));
    }
    if let Some(r#type) = params.r#type() {
        conditions = conditions.add(functions::Column::Type.eq(r#type));
    }

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    let count = counts::resolve(project, frontier, params.count, false, &db).await?;
    if count.frozen_functions.is_some()
        || (count.count_type == CountType::Enhancement && count.source_count.is_some())
    {
        let mut records = count_functions(&count, &db).await?;
        let name_filter = params.name().map(|name| name.to_lowercase());
        records.retain(|record| {
            let (_, name, _, kind) = record.metadata();
            name_filter
                .as_deref()
                .is_none_or(|filter| name.to_lowercase().contains(filter))
                && params.r#type().is_none_or(|filter| kind == filter)
        });
        let mut page = Page::<Function>::new();
        page.records = records.len() as u64;
        page.index = params.page();
        page.pages = page.records.div_ceil(params.size());
        let start = ((params.page() - 1).saturating_mul(params.size())).min(page.records) as usize;
        page.items = records
            .into_iter()
            .skip(start)
            .take(params.size() as usize)
            .collect();
        page.size = page.items.len() as u64;
        return Ok(Json(page));
    }
    conditions = conditions.add(functions::Column::CountId.eq(count.count_id));
    let paginator = Functions::find()
        .inner_join(frontiers::Entity)
        .filter(conditions)
        .order_by_asc(functions::Column::Function)
        .paginate(&db, params.size());

    let items = paginator.fetch_page(params.page() - 1).await?;
    let mut page = Page::<Function>::new();
    page.pages = paginator.num_pages().await?;
    page.index = params.page();
    page.size = items.len() as u64;
    page.records = paginator.num_items().await?;
    for item in items {
        page.items.push(translate(item, &db).await?);
    }

    trace!("::: {:?}", json!(page));
    Ok(Json(page))
}

/// Search for a especific Function for a selected Project and Frontier.
#[utoipa::path(
    tag = "Functions",
    get,
    path = "/api/projects/{project}/frontiers/{frontier}/functions/{function}",
    operation_id = "getFunction",
    responses(
        (status = OK, description = "Success", body = Function),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project not founded.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    params(
        ("project" = Uuid, description = "Project Unique ID."),
        ("frontier" = Uuid, Path, description = "Frontier Unique ID."),
        ("function" = Uuid, Path, description = "Function Unique ID."),
        ("count" = Option<Uuid>, Query, description = "Count ID. If omitted, the count is inferred from the live function ID. Specify the count for historical snapshots."),
    ),
    security(("fpa-security" = []))
)]
pub async fn by_id(
    Path((project, frontier, function)): Path<(Uuid, Uuid, Uuid)>,
    Query(query): Query<CountQuery>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    debug!(
        "Select a specific function (project: {} - frontier: {} - function: {})",
        project, frontier, function
    );

    let mut conditions = Condition::all();
    conditions = conditions.add(frontiers::Column::Project.eq(project));
    conditions = conditions.add(functions::Column::Frontier.eq(frontier));
    conditions = conditions.add(functions::Column::Function.eq(function));

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    let count = function_count(project, frontier, function, query.count, false, &db).await?;
    if count.frozen_functions.is_some()
        || (count.count_type == CountType::Enhancement && count.source_count.is_some())
    {
        let selected = count_functions(&count, &db)
            .await?
            .into_iter()
            .find(|record| record.metadata().0 == function)
            .ok_or(Error::NotFound)?;
        return Ok(Json(selected));
    }
    conditions = conditions.add(functions::Column::CountId.eq(count.count_id));
    let data = match Functions::find()
        .inner_join(frontiers::Entity)
        .filter(conditions)
        .one(&db)
        .await
        .unwrap()
    {
        Some(v) => v,
        None => return Err(Error::NotFound),
    };

    let data = Json(translate(data, &db).await?);

    trace!("::: {:?}", data);
    Ok(data)
}

async fn translate(func: Model, db: &DatabaseTransaction) -> Result<Function, Error> {
    trace!("Translate Function: {:?}", func);
    let result = match func.r#type {
        FunctionType::ALI => Function::ALI(FunctionALI {
            id: func.function,
            baseline_function_id: func.baseline_function_id,
            name: func.name,
            description: func.description,
            count_action: func.count_action,
            previous_points: func.previous_points,
            rlrs: load_rlrs(func.function, &db).await?,
        }),
        FunctionType::AIE => Function::AIE(FunctionAIE {
            id: func.function,
            baseline_function_id: func.baseline_function_id,
            name: func.name,
            description: func.description,
            count_action: func.count_action,
            previous_points: func.previous_points,
            rlrs: load_rlrs(func.function, &db).await?,
        }),
        FunctionType::EE | FunctionType::CE | FunctionType::SE => {
            let alrs = load_arls(func.function, db).await?;
            let der_details: Option<TransactionDERs> = func
                .der_details
                .map(serde_json::from_value)
                .transpose()
                .map_err(|_| Error::DerDetailsInvalid)?;
            // References can be renamed or removed independently. Retain the saved
            // detail for correction, but do not report a count for stale selections.
            let der_count = match &der_details {
                Some(details) => count_transaction_ders(details, &alrs).ok(),
                None => func.der_count,
            };
            match func.r#type {
                FunctionType::EE => Function::EE(FunctionEE {
                    id: func.function,
                    baseline_function_id: func.baseline_function_id,
                    name: func.name,
                    description: func.description,
                    count_action: func.count_action,
                    previous_points: func.previous_points,
                    alrs,
                    der_count,
                    der_details,
                }),
                FunctionType::CE => Function::CE(FunctionCE {
                    id: func.function,
                    baseline_function_id: func.baseline_function_id,
                    name: func.name,
                    description: func.description,
                    count_action: func.count_action,
                    previous_points: func.previous_points,
                    alrs,
                    der_count,
                    der_details,
                }),
                FunctionType::SE => Function::SE(FunctionSE {
                    id: func.function,
                    baseline_function_id: func.baseline_function_id,
                    name: func.name,
                    description: func.description,
                    count_action: func.count_action,
                    previous_points: func.previous_points,
                    alrs,
                    der_count,
                    der_details,
                }),
                _ => return Err(Error::NotFunctionTransaction),
            }
        }
    };

    Ok(result)
}

async fn load_arls(function: Uuid, db: &DatabaseTransaction) -> Result<Vec<FunctionData>, Error> {
    trace!("Load ARLS for Function: {:?}", function);
    let mut result = Vec::<FunctionData>::new();

    let alrs: Vec<functions_datas::Model> = FunctionsDatas::find()
        .inner_join(alrs::Entity)
        .filter(Condition::all().add(alrs::Column::Function.eq(function)))
        .all(db)
        .await?;

    for alr in alrs {
        let data = match alr.r#type {
            FunctionType::ALI => FunctionData::ALI(FunctionALI {
                id: alr.function,
                baseline_function_id: alr.baseline_function_id,
                name: alr.name,
                description: alr.description,
                count_action: alr.count_action,
                previous_points: alr.previous_points,
                rlrs: load_rlrs(alr.function, &db).await?,
            }),
            FunctionType::AIE => FunctionData::AIE(FunctionAIE {
                id: alr.function,
                baseline_function_id: alr.baseline_function_id,
                name: alr.name,
                description: alr.description,
                count_action: alr.count_action,
                previous_points: alr.previous_points,
                rlrs: load_rlrs(alr.function, &db).await?,
            }),
            _ => return Err(Error::NotFunctionData),
        };

        result.push(data);
    }

    Ok(result)
}

async fn load_rlrs(function: Uuid, db: &DatabaseTransaction) -> Result<Vec<RLR>, Error> {
    trace!("Load RLRS for Function: {:?}", function);
    let mut result = Vec::<RLR>::new();

    let rlrs = Rlrs::find()
        .filter(Condition::all().add(rlrs::Column::Function.eq(function)))
        .all(db)
        .await?;

    for rlr in rlrs {
        let mut ders = Vec::<DER>::new();
        let der = Ders::find()
            .filter(
                Condition::all()
                    .add(ders::Column::Function.eq(rlr.function))
                    .add(ders::Column::Rlr.eq(rlr.name.clone())),
            )
            .all(db)
            .await?;
        for d in der {
            ders.push(DER {
                logical_key: None,
                name: d.name,
                description: d.description,
            });
        }

        result.push(RLR {
            name: rlr.name,
            description: rlr.description,
            ders,
        });
    }

    Ok(result)
}

/// Create a new Function for a selected Project and Frontier.
#[utoipa::path(
    tag = "Functions",
    post,
    path = "/api/projects/{project}/frontiers/{frontier}/functions",
    operation_id = "createFunction",
    responses(
        (status = CREATED, description = "Success.", body = Function, headers(("Location", description = "New function address."))),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project or Frontier not founded.", body = ErrorResponse),
        (status = NOT_ACCEPTABLE, description = "Invalid function action, previous points, DER measurement or file reference.", body = ErrorResponse),
        (status = CONFLICT, description = "The selected count is finalized and read-only.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    params(
        ("project" = Uuid, Path, description = "Project Unique ID."),
        ("frontier" = Uuid, Path, description = "Frontier Unique ID."),
        CountQuery,
    ),
    security(("fpa-security" = []))
)]
pub async fn create(
    Path((project, frontier)): Path<(Uuid, Uuid)>,
    Query(query): Query<CountQuery>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
    Json(params): Json<FunctionParam>,
) -> Result<impl IntoResponse, Error> {
    debug!(
        "Create a new function (project: {} - frontier: {} - params: {:?})",
        project, frontier, params
    );

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    let config = state.configuration();

    let count = counts::resolve(project, frontier, query.count, true, &db).await?;
    let count_type = count.count_type;
    let (kind, action, previous) = params.scope();
    let action = action.unwrap_or_else(|| {
        if count_type == CountType::Enhancement && count.source_count.is_some() {
            CountAction::Added
        } else {
            CountAction::Regular
        }
    });
    validate_count_scope(count_type, &kind, action, previous)?;
    let (id, function) = match params {
        FunctionParam::ALI(_) | FunctionParam::AIE(_) => {
            insert_function_data(
                params,
                frontier,
                count.count_id,
                action,
                previous,
                &db,
                &ctx,
            )
            .await?
        }
        FunctionParam::EE(_) | FunctionParam::CE(_) | FunctionParam::SE(_) => {
            insert_function_transaction(
                params,
                frontier,
                count.count_id,
                action,
                previous,
                &db,
                &ctx,
            )
            .await?
        }
    };

    let function = if count_type == CountType::Enhancement && count.source_count.is_some() {
        count_functions(&count, &db)
            .await?
            .into_iter()
            .find(|record| record.metadata().0 == id)
            .unwrap_or(function)
    } else {
        function
    };
    match db.commit().await {
        Ok(it) => it,
        Err(_) => return Err(Error::DatabaseTransaction),
    };

    let location = Uri::builder()
        .scheme(config.scheme.clone())
        .authority(format!(
            "{}:{}",
            config.authority.clone(),
            config.port.clone()
        ))
        .path_and_query(format!(
            "/api/projects/{}/frontiers/{}/functions/{}?count={}",
            project, frontier, id, count.count_id
        ))
        .build()
        .unwrap()
        .to_string()
        .parse()
        .unwrap();
    trace!("::: {:?}", location);

    let mut header = HeaderMap::new();
    header.insert("Location", location);

    trace!("::: {:?}", json!(function));
    Ok((StatusCode::CREATED, header, Json(function)))
}

async fn insert_function_transaction(
    data: FunctionParam,
    frontier: Uuid,
    count_id: Uuid,
    action: CountAction,
    previous: Option<i32>,
    db: &DatabaseTransaction,
    ctx: &Context,
) -> Result<(Uuid, Function), Error> {
    trace!("Insert Function Transaction: {:?}", data);

    let mut function = functions_transactions::ActiveModel {
        function: Set(Uuid::now_v7()),
        frontier: Set(frontier),
        count_id: Set(count_id),
        tenant: Set(ctx.tenant().clone()),
        count_action: Set(action),
        previous_points: Set(previous),
        ..Default::default()
    };

    let alrs;
    let der_details;
    match data {
        FunctionParam::EE(data) => {
            function.r#type = Set(FunctionType::EE);
            function.name = Set(data.name.to_owned());
            function.description = Set(data.description.to_owned());
            der_details = data.der_details;
            function.der_count = Set(if der_details.is_none() {
                validate_der_count(data.der_count)?
            } else {
                None
            });
            alrs = data.alrs;
        }
        FunctionParam::CE(data) => {
            function.r#type = Set(FunctionType::CE);
            function.name = Set(data.name.to_owned());
            function.description = Set(data.description.to_owned());
            der_details = data.der_details;
            function.der_count = Set(if der_details.is_none() {
                validate_der_count(data.der_count)?
            } else {
                None
            });
            alrs = data.alrs;
        }
        FunctionParam::SE(data) => {
            function.r#type = Set(FunctionType::SE);
            function.name = Set(data.name.to_owned());
            function.description = Set(data.description.to_owned());
            der_details = data.der_details;
            function.der_count = Set(if der_details.is_none() {
                validate_der_count(data.der_count)?
            } else {
                None
            });
            alrs = data.alrs;
        }
        _ => return Err(Error::NotFunctionTransaction),
    };
    validate_alrs(count_id, &alrs, &[], db).await?;
    let function = function.insert(db).await?;

    for alr in alrs {
        let item = alrs::ActiveModel {
            function: Set(function.function),
            tenant: Set(ctx.tenant().clone()),
            alr: Set(alr.id),
        };
        item.insert(db).await?;
    }

    let function = store_transaction_ders(function, der_details, db).await?;
    let id = function.function;
    Ok((id, translate(function.into(), db).await?))
}

async fn insert_function_data(
    data: FunctionParam,
    frontier: Uuid,
    count_id: Uuid,
    action: CountAction,
    previous: Option<i32>,
    db: &DatabaseTransaction,
    ctx: &Context,
) -> Result<(Uuid, Function), Error> {
    trace!("Insert Function Data: {:?}", data);

    let mut function = functions_datas::ActiveModel {
        function: Set(Uuid::now_v7()),
        frontier: Set(frontier),
        count_id: Set(count_id),
        tenant: Set(ctx.tenant().clone()),
        count_action: Set(action),
        previous_points: Set(previous),
        ..Default::default()
    };

    let mut rlrs = Vec::<RLR>::new();
    match data {
        FunctionParam::ALI(data) => {
            function.r#type = Set(FunctionType::ALI);
            function.name = Set(data.name.to_owned());
            function.description = Set(data.description.to_owned());
            rlrs = data.rlrs;
        }
        FunctionParam::AIE(data) => {
            function.r#type = Set(FunctionType::AIE);
            function.name = Set(data.name.to_owned());
            function.description = Set(data.description.to_owned());
            rlrs = data.rlrs;
        }
        _ => return Err(Error::NotFunctionData),
    };
    let function = function.insert(db).await?;

    for rlr in rlrs.to_vec() {
        let item = rlrs::ActiveModel {
            function: Set(function.function),
            name: Set(rlr.name.clone()),
            tenant: Set(ctx.tenant().clone()),
            description: Set(rlr.description),
        };
        item.insert(db).await?;

        for der in rlr.ders {
            let item = ders::ActiveModel {
                function: Set(function.function),
                rlr: Set(rlr.name.clone()),
                name: Set(der.name),
                tenant: Set(ctx.tenant().clone()),
                description: Set(der.description),
            };
            item.insert(db).await?;
        }
    }

    let result = match function.r#type {
        FunctionType::ALI => Function::ALI(FunctionALI {
            id: function.function,
            baseline_function_id: function.baseline_function_id,
            name: function.name,
            description: function.description,
            count_action: function.count_action,
            previous_points: function.previous_points,
            rlrs: rlrs,
        }),
        FunctionType::AIE => Function::AIE(FunctionAIE {
            id: function.function,
            baseline_function_id: function.baseline_function_id,
            name: function.name,
            description: function.description,
            count_action: function.count_action,
            previous_points: function.previous_points,
            rlrs: rlrs,
        }),
        _ => return Err(Error::FunctionCreate),
    };

    Ok((function.function, result))
}

/// Update a existing Function.
#[utoipa::path(
    tag = "Functions",
    put,
    path = "/api/projects/{project}/frontiers/{frontier}/functions/{function}",
    operation_id = "updateFunction",
    responses(
        (status = OK, description = "Success.", body = Function),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project or Frontier not founded.", body = ErrorResponse),
        (status = NOT_ACCEPTABLE, description = "Function type, count action, previous points, DER measurement or file reference is invalid.", body = ErrorResponse),
        (status = CONFLICT, description = "The name is duplicated or the selected count is finalized.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse)
    ),
    params(
        ("project" = Uuid, Path, description = "Project Unique ID."),
        ("frontier" = Uuid, Path, description = "Frontier Unique ID."),
        ("function" = Uuid, Path, description = "Functions Unique ID."),
        ("count" = Option<Uuid>, Query, description = "Count ID. If omitted, the count is inferred from the live function ID. Specify the count for historical snapshots."),
    ),
    security(("fpa-security" = []))
)]
pub async fn update(
    Path((project, frontier, function)): Path<(Uuid, Uuid, Uuid)>,
    Query(query): Query<CountQuery>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
    Json(params): Json<FunctionParam>,
) -> Result<impl IntoResponse, Error> {
    debug!(
        "Update a existing function (project: {} - frontier: {} - function: {} - params: {:?})",
        project, frontier, function, params
    );

    let mut conditions = Condition::all();
    conditions = conditions.add(frontiers::Column::Project.eq(project));
    conditions = conditions.add(functions::Column::Frontier.eq(frontier));
    conditions = conditions.add(functions::Column::Function.eq(function));

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    let count = function_count(project, frontier, function, query.count, true, &db).await?;
    let count_type = count.count_type;
    conditions = conditions.add(functions::Column::CountId.eq(count.count_id));
    let data = match Functions::find()
        .inner_join(frontiers::Entity)
        .filter(conditions)
        .one(&db)
        .await?
    {
        Some(v) => v,
        None => return Err(Error::NotFound),
    };

    let (kind, requested_action, requested_previous) = params.scope();
    let action = requested_action.unwrap_or(data.count_action);
    let previous = if action == CountAction::Changed {
        requested_previous.or(data.previous_points)
    } else {
        requested_previous
    };
    validate_count_scope(count_type, &kind, action, previous)?;
    let data = match params {
        FunctionParam::ALI(value) => {
            if data.r#type != FunctionType::ALI {
                return Err(Error::FunctionTypeUpdateError);
            }
            update_function_data(
                function,
                value.name,
                value.description,
                value.rlrs,
                action,
                previous,
                &db,
            )
            .await?
        }
        FunctionParam::AIE(value) => {
            if data.r#type != FunctionType::AIE {
                return Err(Error::FunctionTypeUpdateError);
            }
            update_function_data(
                function,
                value.name,
                value.description,
                value.rlrs,
                action,
                previous,
                &db,
            )
            .await?
        }
        FunctionParam::EE(value) => {
            if data.r#type != FunctionType::EE {
                return Err(Error::FunctionTypeUpdateError);
            }
            update_function_transaction(
                function,
                value.name,
                value.description,
                value.der_count,
                value.der_details,
                value.alrs,
                action,
                previous,
                &db,
            )
            .await?
        }
        FunctionParam::CE(value) => {
            if data.r#type != FunctionType::CE {
                return Err(Error::FunctionTypeUpdateError);
            }
            update_function_transaction(
                function,
                value.name,
                value.description,
                value.der_count,
                value.der_details,
                value.alrs,
                action,
                previous,
                &db,
            )
            .await?
        }
        FunctionParam::SE(value) => {
            if data.r#type != FunctionType::SE {
                return Err(Error::FunctionTypeUpdateError);
            }
            update_function_transaction(
                function,
                value.name,
                value.description,
                value.der_count,
                value.der_details,
                value.alrs,
                action,
                previous,
                &db,
            )
            .await?
        }
    };

    let data = if count_type == CountType::Enhancement && count.source_count.is_some() {
        count_functions(&count, &db)
            .await?
            .into_iter()
            .find(|record| record.metadata().0 == function)
            .unwrap_or(data)
    } else {
        data
    };
    match db.commit().await {
        Ok(it) => it,
        Err(_) => return Err(Error::DatabaseTransaction),
    };

    trace!("::: {:?}", json!(data));
    Ok(Json(data))
}

async fn update_function_data(
    function: Uuid,
    name: String,
    description: Option<String>,
    rlrs: Vec<RLR>,
    action: CountAction,
    previous: Option<i32>,
    db: &DatabaseTransaction,
) -> Result<Function, Error> {
    trace!("Update Function Data: {:?}", function);

    let data = FunctionsDatas::find()
        .filter(functions_datas::Column::Function.eq(function))
        .one(db)
        .await?
        .unwrap();

    let mut data: functions_datas::ActiveModel = data.into();
    data.name = Set(name);
    data.description = Set(description);
    data.count_action = Set(action);
    data.previous_points = Set(previous);

    let data: functions_datas::Model = match data.update(db).await {
        Ok(v) => v,
        Err(e) => {
            match e.sql_err() {
                Some(sea_orm::SqlErr::UniqueConstraintViolation(_)) => {
                    return Err(Error::FunctionNameDuplicated)
                }
                _ => return Err(Error::FunctionUpdate),
            };
        }
    };

    delete_related_rlrs(function, db).await?;

    for rlr in rlrs {
        let item = rlrs::ActiveModel {
            function: Set(function),
            name: Set(rlr.name.clone()),
            tenant: Set(data.tenant.clone()),
            description: Set(rlr.description),
        };
        item.insert(db).await?;

        for der in rlr.ders {
            let item = ders::ActiveModel {
                function: Set(function),
                rlr: Set(rlr.name.clone()),
                name: Set(der.name),
                tenant: Set(data.tenant.clone()),
                description: Set(der.description),
            };
            item.insert(db).await?;
        }
    }

    let data = translate(data.into(), db).await?;
    Ok(data)
}

async fn delete_related_rlrs(function: Uuid, db: &DatabaseTransaction) -> Result<(), Error> {
    Rlrs::delete_many()
        .filter(rlrs::Column::Function.eq(function))
        .exec(db)
        .await?;
    Ok(())
}

async fn update_function_transaction(
    function: Uuid,
    name: String,
    description: Option<String>,
    der_count: Option<i32>,
    der_details: Option<TransactionDERs>,
    alrs: Vec<ALR>,
    action: CountAction,
    previous: Option<i32>,
    db: &DatabaseTransaction,
) -> Result<Function, Error> {
    trace!("Update Function Transaction: {:?}", function);

    let data: functions_transactions::Model = FunctionsTransactions::find()
        .filter(functions_transactions::Column::Function.eq(function))
        .one(db)
        .await?
        .unwrap();

    let existing = Alrs::find()
        .filter(alrs::Column::Function.eq(function))
        .all(db)
        .await?
        .into_iter()
        .map(|reference| reference.alr)
        .collect::<Vec<_>>();
    validate_alrs(data.count_id, &alrs, &existing, db).await?;
    let mut data: functions_transactions::ActiveModel = data.into();
    data.name = Set(name);
    data.description = Set(description);
    data.count_action = Set(action);
    data.previous_points = Set(previous);
    // Old clients may update a transaction without sending its detailed measurement.
    // Once details are recorded, their derived count is the only authoritative value.
    if der_details.is_none() && data.der_details.as_ref().is_none() {
        if let Some(count) = validate_der_count(der_count)? {
            data.der_count = Set(Some(count));
        }
    }

    let data: functions_transactions::Model = match data.update(db).await {
        Ok(v) => v,
        Err(e) => {
            match e.sql_err() {
                Some(sea_orm::SqlErr::UniqueConstraintViolation(_)) => {
                    return Err(Error::FunctionNameDuplicated)
                }
                _ => return Err(Error::FunctionUpdate),
            };
        }
    };

    delete_related_alrs(function, db).await?;

    for alr in alrs {
        let item = alrs::ActiveModel {
            function: Set(function),
            tenant: Set(data.tenant.clone()),
            alr: Set(alr.id),
        };
        item.insert(db).await?;
    }

    let data = store_transaction_ders(data, der_details, db).await?;
    let data = translate(data.into(), db).await?;
    Ok(data)
}

async fn delete_related_alrs(function: Uuid, db: &DatabaseTransaction) -> Result<(), Error> {
    Alrs::delete_many()
        .filter(alrs::Column::Function.eq(function))
        .exec(db)
        .await?;
    Ok(())
}

/// Remove a function from an editable count.
/// A baseline function removed from an enhancement remains represented as a deletion in its measured history.
#[utoipa::path(
    tag = "Functions",
    delete,
    path = "/api/projects/{project}/frontiers/{frontier}/functions/{function}",
    operation_id = "deleteFunction",
    responses(
        (status = NO_CONTENT, description = "Success."),
        (status = UNAUTHORIZED, description = "User not authorized.", body = ErrorResponse),
        (status = NOT_FOUND, description = "Project or Frontier not founded.", body = ErrorResponse),
        (status = PRECONDITION_FAILED, description = "Function has related records.", body = ErrorResponse),
        (status = CONFLICT, description = "The selected count is finalized and read-only.", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "FPA Management service unavailable.", body = ErrorResponse),
    ),
    params(
        ("project" = Uuid, Path, description = "Project Unique ID."),
        ("frontier" = Uuid, Path, description = "Frontier Unique ID."),
        ("function" = Uuid, Path, description = "Functions Unique ID."),
        ("count" = Option<Uuid>, Query, description = "Count ID. If omitted, the count is inferred from the live function ID. Specify the count for historical snapshots."),
    ),
    security(("fpa-security" = []))
)]
pub async fn remove(
    Path((project, frontier, function)): Path<(Uuid, Uuid, Uuid)>,
    Query(query): Query<CountQuery>,
    context: Option<Context>,
    state: State<Arc<AppState>>,
) -> Result<impl IntoResponse, Error> {
    debug!(
        "Remove a existing function (project: {} - frontier: {} - function: {})",
        project, frontier, function
    );

    let mut conditions = Condition::all();
    conditions = conditions.add(frontiers::Column::Project.eq(project));
    conditions = conditions.add(functions::Column::Frontier.eq(frontier));
    conditions = conditions.add(functions::Column::Function.eq(function));

    let ctx = context.unwrap();
    let db = state.connection(ctx.tenant()).await?;
    let count = function_count(project, frontier, function, query.count, true, &db).await?;
    conditions = conditions.add(functions::Column::CountId.eq(count.count_id));
    let data = match Functions::find()
        .inner_join(frontiers::Entity)
        .filter(conditions)
        .one(&db)
        .await?
    {
        Some(v) => v,
        None => return Err(Error::NotFound),
    };

    match data.delete(&db).await {
        Ok(v) => {
            if v.rows_affected != 1 {
                return Err(Error::MultipleRowsAffected);
            }
        }
        Err(_) => {
            return Err(Error::FunctionConstraints);
        }
    };
    match db.commit().await {
        Ok(it) => it,
        Err(_) => return Err(Error::DatabaseTransaction),
    }

    trace!("::: Function {} removed.", function);
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use axum::{extract::Query, http::Uri};

    use super::{page, FunctionsParams};

    fn parse(
        query: &str,
    ) -> Result<Query<FunctionsParams>, axum::extract::rejection::QueryRejection> {
        let uri: Uri = format!("/?{query}").parse().expect("test URI is valid");
        Query::try_from_uri(&uri)
    }

    #[test]
    fn function_pagination_defaults_when_parameters_are_missing() {
        let Query(params) = parse("").expect("empty query should use defaults");

        assert_eq!(params.page(), 1);
        assert_eq!(params.size(), 10);
    }

    #[test]
    fn function_pagination_rejects_invalid_page_and_size() {
        assert!(parse("page=0").is_err());
        assert!(parse("page=9223372036854775807&size=50").is_err());
        assert!(parse(&format!("page={}&size=50", page::MAX_PAGE + 1)).is_err());
        assert!(parse("size=0").is_err());
        assert!(parse("size=51").is_err());
    }
}

fn validate_der_count(count: Option<i32>) -> Result<Option<i32>, Error> {
    if count.is_some_and(|value| value < 1) {
        return Err(Error::DerCountInvalid);
    }
    Ok(count)
}

fn logical_der_key(name: &str, key: Option<&str>) -> Result<String, Error> {
    let key = key
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .unwrap_or(name.trim());
    if key.is_empty() || key.chars().count() > 255 {
        return Err(Error::DerDetailsInvalid);
    }
    Ok(key.to_lowercase())
}

fn count_transaction_ders(details: &TransactionDERs, alrs: &[FunctionData]) -> Result<i32, Error> {
    let mut elements = HashSet::new();
    let mut occurrences = std::collections::HashMap::new();
    for der in &details.selected {
        let exists = alrs.iter().any(|file| {
            let (id, rlrs) = match file {
                FunctionData::ALI(file) => (file.id, &file.rlrs),
                FunctionData::AIE(file) => (file.id, &file.rlrs),
            };
            id == der.function
                && rlrs.iter().any(|rlr| {
                    rlr.name == der.rlr && rlr.ders.iter().any(|element| element.name == der.name)
                })
        });
        if !exists {
            return Err(Error::DerDetailsInvalid);
        }
        let logical_key = logical_der_key(&der.name, der.logical_key.as_deref())?;
        let occurrence = (der.function, &der.rlr, &der.name);
        if occurrences
            .insert(occurrence, logical_key.clone())
            .is_some_and(|old| old != logical_key)
        {
            return Err(Error::DerDetailsInvalid);
        }
        elements.insert(logical_key);
    }
    let mut specific = HashSet::new();
    for der in &details.specific {
        let name = der.name.trim();
        if name.is_empty() || name.chars().count() > 255 {
            return Err(Error::DerDetailsInvalid);
        }
        let key = logical_der_key(name, der.logical_key.as_deref())?;
        if !specific.insert((name.to_lowercase(), key.clone())) {
            return Err(Error::DerDetailsInvalid);
        }
        elements.insert(key);
    }
    let count = i32::try_from(elements.len()).map_err(|_| Error::DerDetailsInvalid)?;
    validate_der_count(Some(count))?;
    Ok(count)
}

async fn store_transaction_ders(
    function: functions_transactions::Model,
    details: Option<TransactionDERs>,
    db: &DatabaseTransaction,
) -> Result<functions_transactions::Model, Error> {
    let Some(details) = details else {
        return Ok(function);
    };
    let alrs = load_arls(function.function, db).await?;
    let count = count_transaction_ders(&details, &alrs)?;
    let mut data: functions_transactions::ActiveModel = function.into();
    data.der_count = Set(Some(count));
    data.der_details = Set(Some(
        serde_json::to_value(details).map_err(|_| Error::DerDetailsInvalid)?,
    ));
    Ok(data.update(db).await?)
}

#[cfg(test)]
mod counting_tests {
    use super::*;

    #[test]
    fn validates_count_actions_and_previous_weights() {
        assert!(validate_count_scope(
            CountType::Application,
            &FunctionType::ALI,
            CountAction::Conversion,
            None
        )
        .is_err());
        assert!(validate_count_scope(
            CountType::Development,
            &FunctionType::EE,
            CountAction::Conversion,
            None
        )
        .is_ok());
        assert!(validate_count_scope(
            CountType::Enhancement,
            &FunctionType::ALI,
            CountAction::Changed,
            Some(7)
        )
        .is_ok());
        assert!(validate_count_scope(
            CountType::Enhancement,
            &FunctionType::ALI,
            CountAction::Changed,
            Some(3)
        )
        .is_err());
        assert!(validate_count_scope(
            CountType::Enhancement,
            &FunctionType::ALI,
            CountAction::Changed,
            None
        )
        .is_err());
    }

    #[test]
    fn groups_equal_logical_elements_across_files_and_specific_fields() {
        let first = Uuid::now_v7();
        let second = Uuid::now_v7();
        let element = || DER {
            name: "Customer ID".into(),
            description: None,
            logical_key: None,
        };
        let file = |id| {
            FunctionData::ALI(FunctionALI {
                id,
                baseline_function_id: None,
                name: id.to_string(),
                description: None,
                count_action: CountAction::Regular,
                previous_points: None,
                rlrs: vec![RLR {
                    name: "R".into(),
                    description: None,
                    ders: vec![element()],
                }],
            })
        };
        let mut details = TransactionDERs {
            selected: [first, second]
                .into_iter()
                .map(|function| ReferencedDER {
                    function,
                    rlr: "R".into(),
                    name: "Customer ID".into(),
                    logical_key: None,
                })
                .collect(),
            specific: vec![element()],
        };
        let files = vec![file(first), file(second)];
        assert_eq!(count_transaction_ders(&details, &files).unwrap(), 1);
        details.selected[1].logical_key = Some("Billing customer ID".into());
        assert_eq!(count_transaction_ders(&details, &files).unwrap(), 2);
        details.specific[0].name = "Customer number".into();
        details.specific[0].logical_key = Some("customer id".into());
        assert_eq!(count_transaction_ders(&details, &files).unwrap(), 2);
        details.selected[0].name = "missing".into();
        assert!(count_transaction_ders(&details, &files).is_err());
    }
}

/// Reuse the delivered baseline for the next measurement. Both the old count and its snapshot remain intact.
pub async fn copy_baseline(
    source: &frontier_counts::Model,
    target: &frontier_counts::Model,
    db: &DatabaseTransaction,
    ctx: &Context,
) -> Result<(), Error> {
    let mut records = count_functions(source, db).await?;
    records.retain(|record| {
        !matches!(
            record.metadata().2,
            CountAction::Deleted | CountAction::Conversion
        )
    });
    let mut ids = std::collections::HashMap::new();
    let mut transactions = Vec::new();
    for record in records {
        let (old_id, _, _, _) = record.metadata();
        let params = match record {
            Function::ALI(f) => FunctionParam::ALI(FunctionALIParam {
                name: f.name,
                description: f.description,
                rlrs: f.rlrs,
                count_action: None,
                previous_points: None,
            }),
            Function::AIE(f) => FunctionParam::AIE(FunctionAIEParam {
                name: f.name,
                description: f.description,
                rlrs: f.rlrs,
                count_action: None,
                previous_points: None,
            }),
            other => {
                transactions.push(other);
                continue;
            }
        };
        let (id, _) = insert_function_data(
            params,
            target.frontier,
            target.count_id,
            CountAction::Regular,
            None,
            db,
            ctx,
        )
        .await?;
        Functions::update_many()
            .filter(functions::Column::Function.eq(id))
            .filter(functions::Column::CountId.eq(target.count_id))
            .col_expr(
                functions::Column::BaselineFunctionId,
                sea_orm::sea_query::Expr::value(old_id),
            )
            .exec(db)
            .await?;
        ids.insert(old_id, id);
    }
    fn remap(
        ids: &std::collections::HashMap<Uuid, Uuid>,
        alrs: Vec<FunctionData>,
        mut details: Option<TransactionDERs>,
    ) -> Result<(Vec<ALR>, Option<TransactionDERs>), Error> {
        let references = alrs
            .into_iter()
            .map(|file| {
                let id = match file {
                    FunctionData::ALI(f) => f.id,
                    FunctionData::AIE(f) => f.id,
                };
                ids.get(&id)
                    .map(|id| ALR { id: *id })
                    .ok_or(Error::CountMetadataInvalid)
            })
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(details) = &mut details {
            for der in &mut details.selected {
                der.function = *ids.get(&der.function).ok_or(Error::CountMetadataInvalid)?;
            }
        }
        Ok((references, details))
    }
    for record in transactions {
        let old_id = record.metadata().0;
        macro_rules! transaction {
            ($value:expr, $variant:ident, $param:ident) => {{
                let f = $value;
                let (alrs, der_details) = remap(&ids, f.alrs, f.der_details)?;
                FunctionParam::$variant($param {
                    name: f.name,
                    description: f.description,
                    count_action: None,
                    previous_points: None,
                    der_count: f.der_count,
                    der_details,
                    alrs,
                })
            }};
        }
        let params = match record {
            Function::EE(f) => transaction!(f, EE, FunctionEEParam),
            Function::CE(f) => transaction!(f, CE, FunctionCEParam),
            Function::SE(f) => transaction!(f, SE, FunctionSEParam),
            _ => unreachable!(),
        };
        let (id, _) = insert_function_transaction(
            params,
            target.frontier,
            target.count_id,
            CountAction::Regular,
            None,
            db,
            ctx,
        )
        .await?;
        Functions::update_many()
            .filter(functions::Column::Function.eq(id))
            .filter(functions::Column::CountId.eq(target.count_id))
            .col_expr(
                functions::Column::BaselineFunctionId,
                sea_orm::sea_query::Expr::value(old_id),
            )
            .exec(db)
            .await?;
    }
    Ok(())
}
