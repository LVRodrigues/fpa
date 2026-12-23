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
    pub created_at: DateTimeWithTimeZone,
    pub use_adjustment_factors: bool,
    pub use_empirical_factors: bool,
    /// Finalization time. Null identifies an editable draft.
    #[schema(value_type = Option<String>, format = DateTime)]
    pub closed_at: Option<DateTimeWithTimeZone>,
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
    pub reconciled_at: Option<DateTimeWithTimeZone>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
impl ActiveModelBehavior for ActiveModel {}
