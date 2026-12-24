use super::sea_orm_active_enums::CountType;
use crate::handlers::count_results::CountResult;
use sea_orm::entity::prelude::*;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, ToSchema)]
#[sea_orm(table_name = "frontier_counts")]
#[schema(as = FrontierCount)]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub count_id: Uuid,
    pub frontier: Uuid,
    #[serde(skip)]
    pub tenant: Uuid,
    /// Finalized source count used to copy or derive the baseline.
    pub source_count: Option<Uuid>,
    /// Automatically generated application inventory associated with a finalized delivery.
    pub generated_application: bool,
    pub name: String,
    pub stage: String,
    pub count_type: CountType,
    #[schema(value_type = String, format = DateTime)]
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: TimeDateTimeWithTimeZone,
    pub use_adjustment_factors: bool,
    pub use_empirical_factors: bool,
    /// Finalization time. Null identifies an editable draft.
    #[schema(value_type = Option<String>, format = DateTime)]
    #[serde(with = "time::serde::rfc3339::option")]
    pub closed_at: Option<TimeDateTimeWithTimeZone>,
    #[serde(skip)]
    pub frozen_functions: Option<Json>,
    /// Frozen measurement, available after finalization.
    #[schema(value_type = Option<CountResult>)]
    pub result: Option<Json>,
    #[serde(skip)]
    pub original_frozen_functions: Option<Json>,
    /// Original measurement retained for audit after reconciliation.
    #[schema(value_type = Option<CountResult>)]
    pub original_result: Option<Json>,
    #[schema(value_type = Option<String>, format = DateTime)]
    #[serde(with = "time::serde::rfc3339::option")]
    pub reconciled_at: Option<TimeDateTimeWithTimeZone>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
impl ActiveModelBehavior for ActiveModel {}

#[test]
fn timestamps_are_rfc3339_or_null() {
    let timestamp = time::macros::datetime!(2026-01-02 03:04:05.123456 UTC);
    let count = Model {
        count_id: Uuid::nil(),
        frontier: Uuid::nil(),
        tenant: Uuid::nil(),
        source_count: None,
        generated_application: false,
        name: String::new(),
        stage: String::new(),
        count_type: CountType::Application,
        created_at: timestamp,
        use_adjustment_factors: false,
        use_empirical_factors: false,
        closed_at: Some(timestamp),
        frozen_functions: None,
        result: None,
        original_frozen_functions: None,
        original_result: None,
        reconciled_at: None,
    };

    let json = serde_json::to_value(count).unwrap();
    assert_eq!(json["created_at"], "2026-01-02T03:04:05.123456Z");
    assert_eq!(json["closed_at"], json["created_at"]);
    assert_eq!(json.get("reconciled_at"), Some(&Json::Null));
}
