use super::sea_orm_active_enums::CountType;
use sea_orm::entity::prelude::*;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize)]
#[sea_orm(table_name = "frontier_counts")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub count_id: Uuid,
    pub frontier: Uuid,
    #[serde(skip)]
    pub tenant: Uuid,
    pub source_count: Option<Uuid>,
    pub generated_application: bool,
    pub name: String,
    pub stage: String,
    pub count_type: CountType,
    pub created_at: DateTimeWithTimeZone,
    pub use_adjustment_factors: bool,
    pub use_empirical_factors: bool,
    pub closed_at: Option<DateTimeWithTimeZone>,
    #[serde(skip)]
    pub frozen_functions: Option<Json>,
    pub result: Option<Json>,
    #[serde(skip)]
    pub original_frozen_functions: Option<Json>,
    pub original_result: Option<Json>,
    pub reconciled_at: Option<DateTimeWithTimeZone>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
impl ActiveModelBehavior for ActiveModel {}
