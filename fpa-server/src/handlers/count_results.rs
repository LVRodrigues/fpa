//! Authoritative result saved when a count is finalized. The thresholds mirror the client estimator.
use super::functions::{Function, FunctionData, RLR};
use crate::{
    error::Error,
    model::{
        empiricals, factors, frontier_counts,
        prelude::*,
        sea_orm_active_enums::{
            CountAction, CountType, EmpiricalType, FunctionType, InfluenceType,
        },
    },
};
use sea_orm::{ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter};
use serde::Serialize;
use std::collections::HashSet;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
/// Measurement of an individual function in the finalized snapshot.
pub struct FunctionResult {
    id: Uuid,
    der_count: Option<i32>,
    reference_count: usize,
    complexity: Option<&'static str>,
    pub(crate) points: Option<i32>,
}

fn data_counts(records: &[RLR]) -> (Option<i32>, usize) {
    let elements = records
        .iter()
        .flat_map(|r| r.ders.iter())
        .map(|d| d.name.trim().to_lowercase())
        .collect::<HashSet<_>>();
    (i32::try_from(elements.len()).ok(), records.len())
}
fn transaction_counts(der_count: Option<i32>, records: &[FunctionData]) -> (Option<i32>, usize) {
    let count = records
        .iter()
        .map(|f| match f {
            FunctionData::ALI(v) => v.id,
            FunctionData::AIE(v) => v.id,
        })
        .collect::<HashSet<_>>()
        .len();
    (der_count, count)
}
pub(crate) fn function_result(record: &Function) -> FunctionResult {
    let (id, _, _, kind) = record.metadata();
    let (der_count, reference_count) = match record {
        Function::ALI(v) => data_counts(&v.rlrs),
        Function::AIE(v) => data_counts(&v.rlrs),
        Function::EE(v) => transaction_counts(v.der_count, &v.alrs),
        Function::CE(v) => transaction_counts(v.der_count, &v.alrs),
        Function::SE(v) => transaction_counts(v.der_count, &v.alrs),
    };
    let data = matches!(kind, FunctionType::ALI | FunctionType::AIE);
    let mut result = FunctionResult {
        id,
        der_count,
        reference_count,
        complexity: None,
        points: None,
    };
    let Some(der) = der_count.filter(|n| *n > 0) else {
        return result;
    };
    if data && reference_count == 0 {
        return result;
    }
    let (row, column) = if data {
        (
            if reference_count <= 1 {
                0
            } else if reference_count <= 5 {
                1
            } else {
                2
            },
            if der <= 19 {
                0
            } else if der <= 50 {
                1
            } else {
                2
            },
        )
    } else if kind == FunctionType::EE {
        (
            if reference_count <= 1 {
                0
            } else if reference_count == 2 {
                1
            } else {
                2
            },
            if der <= 4 {
                0
            } else if der <= 15 {
                1
            } else {
                2
            },
        )
    } else {
        (
            if reference_count <= 1 {
                0
            } else if reference_count <= 3 {
                1
            } else {
                2
            },
            if der <= 5 {
                0
            } else if der <= 19 {
                1
            } else {
                2
            },
        )
    };
    let complexity = [[0, 0, 1], [0, 1, 2], [1, 2, 2]][row][column];
    let weights = match kind {
        FunctionType::ALI => [7, 10, 15],
        FunctionType::AIE => [5, 7, 10],
        FunctionType::EE | FunctionType::CE => [3, 4, 6],
        FunctionType::SE => [4, 5, 7],
    };
    result.complexity = Some(["low", "average", "high"][complexity]);
    result.points = Some(weights[complexity]);
    result
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
/// Unadjusted points by function action and registered baseline size.
struct Breakdown {
    regular: Option<i32>,
    added: Option<i32>,
    changed: Option<i32>,
    deleted: Option<i32>,
    conversion: Option<i32>,
    /// Registered application size before an enhancement.
    baseline_before: Option<i32>,
    /// Registered application size after the measurement, excluding conversion.
    baseline_after: Option<i32>,
}
#[derive(Serialize, ToSchema)]
/// Estimated effort in hours, based on the enabled empirical factors.
struct Effort {
    productivity: i32,
    base: f64,
    planning: f64,
    coordination: f64,
    testing: f64,
    deployment: f64,
    total: f64,
}
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
/// Measurement preserved when a count is finalized. Null totals indicate incomplete measurements or inactive effort estimation.
pub struct CountResult {
    functions: Vec<FunctionResult>,
    breakdown: Breakdown,
    incomplete: usize,
    /// Sum of the contributions that could be measured.
    counted_points: i32,
    /// Unadjusted function points for this count type.
    unadjusted: Option<i32>,
    adjusted: Option<f64>,
    multiplier: Option<f64>,
    effort: Option<Effort>,
}

fn total(values: impl IntoIterator<Item = Option<i32>>) -> Option<i32> {
    values.into_iter().sum()
}
fn previous(record: &Function) -> Option<i32> {
    match record {
        Function::ALI(v) => v.previous_points,
        Function::AIE(v) => v.previous_points,
        Function::EE(v) => v.previous_points,
        Function::CE(v) => v.previous_points,
        Function::SE(v) => v.previous_points,
    }
}
fn breakdown(records: &[Function], measured: &[FunctionResult], kind: CountType) -> Breakdown {
    let by_action = |action| {
        total(
            records
                .iter()
                .zip(measured)
                .filter(|(f, _)| f.metadata().2 == action)
                .map(|(_, m)| m.points),
        )
    };
    let regular = by_action(CountAction::Regular);
    let added = by_action(CountAction::Added);
    let changed = by_action(CountAction::Changed);
    let deleted = by_action(CountAction::Deleted);
    let conversion = by_action(CountAction::Conversion);
    let past = total(
        records
            .iter()
            .filter(|f| f.metadata().2 == CountAction::Changed)
            .map(previous),
    );
    Breakdown {
        regular,
        added,
        changed,
        deleted,
        conversion,
        baseline_before: if kind == CountType::Enhancement {
            total([regular, past, deleted])
        } else {
            None
        },
        baseline_after: match kind {
            CountType::Application => regular,
            CountType::Development => total([regular, added]),
            CountType::Enhancement => total([regular, added, changed]),
        },
    }
}
fn multiplier(enabled: bool, factors: &[factors::Model]) -> Option<f64> {
    if !enabled {
        return Some(1.0);
    }
    if factors.len() != 14 {
        return None;
    }
    let influence: i32 = factors
        .iter()
        .map(|f| match f.influence {
            InfluenceType::Absent => 0,
            InfluenceType::Minimum => 1,
            InfluenceType::Moderate => 2,
            InfluenceType::Average => 3,
            InfluenceType::Significant => 4,
            InfluenceType::Strong => 5,
        })
        .sum();
    Some(f64::from(65 + influence) / 100.0)
}
fn effort(adjusted: f64, values: &[empiricals::Model]) -> Option<Effort> {
    let value = |kind| values.iter().find(|v| v.empirical == kind).map(|v| v.value);
    let productivity = value(EmpiricalType::Productivity)?;
    if !(1..=50).contains(&productivity) {
        return None;
    }
    let base = adjusted * f64::from(productivity);
    let additional = |kind| {
        value(kind)
            .filter(|v| (0..=100).contains(v))
            .map(|v| base * f64::from(v) / 100.0)
    };
    let planning = additional(EmpiricalType::Planning)?;
    let coordination = additional(EmpiricalType::Coordination)?;
    let testing = additional(EmpiricalType::Testing)?;
    let deployment = additional(EmpiricalType::Deployment)?;
    Some(Effort {
        productivity,
        base,
        planning,
        coordination,
        testing,
        deployment,
        total: base + planning + coordination + testing + deployment,
    })
}

pub async fn measure(
    count: &frontier_counts::Model,
    records: &[Function],
    db: &DatabaseTransaction,
) -> Result<CountResult, Error> {
    let functions: Vec<_> = records.iter().map(function_result).collect();
    let contributions = records
        .iter()
        .zip(&functions)
        .map(|(record, result)| {
            let action = record.metadata().2;
            let included = count.count_type.accepts(action)
                && (count.count_type != CountType::Enhancement || action != CountAction::Regular);
            if included {
                result.points
            } else {
                Some(0)
            }
        })
        .collect::<Vec<_>>();
    let incomplete = contributions.iter().filter(|v| v.is_none()).count();
    let counted_points = contributions.iter().flatten().sum();
    let unadjusted = total(contributions);
    let factors = Factors::find()
        .filter(factors::Column::CountId.eq(count.count_id))
        .all(db)
        .await?;
    let multiplier = multiplier(count.use_adjustment_factors, &factors);
    let adjusted = unadjusted
        .zip(multiplier)
        .map(|(points, mult)| f64::from(points) * mult);
    let effort = if count.use_empirical_factors && adjusted.is_some() {
        let values = Empiricals::find()
            .filter(empiricals::Column::CountId.eq(count.count_id))
            .all(db)
            .await?;
        adjusted.and_then(|points| effort(points, &values))
    } else {
        None
    };
    Ok(CountResult {
        breakdown: breakdown(records, &functions, count.count_type),
        functions,
        incomplete,
        counted_points,
        unadjusted,
        adjusted,
        multiplier,
        effort,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::functions::{FunctionALI, FunctionEE, DER, RLR};

    #[test]
    fn enhancement_results_preserve_baseline_and_previous_measurement() {
        let existing = Function::ALI(FunctionALI {
            id: Uuid::now_v7(),
            baseline_function_id: None,
            name: "Existing".into(),
            description: None,
            count_action: CountAction::Regular,
            previous_points: None,
            rlrs: vec![RLR {
                name: "Record".into(),
                description: None,
                ders: vec![DER {
                    name: "ID".into(),
                    description: None,
                    logical_key: None,
                }],
            }],
        });
        let changed = Function::EE(FunctionEE {
            id: Uuid::now_v7(),
            baseline_function_id: None,
            name: "Changed".into(),
            description: None,
            count_action: CountAction::Changed,
            previous_points: Some(3),
            alrs: vec![],
            der_count: Some(16),
            der_details: None,
        });
        let functions = vec![existing, changed];
        let results: Vec<_> = functions.iter().map(function_result).collect();
        assert_eq!(results[0].points, Some(7));
        assert_eq!(results[1].points, Some(4));
        let baseline = breakdown(&functions, &results, CountType::Enhancement);
        assert_eq!(baseline.baseline_before, Some(10));
        assert_eq!(baseline.baseline_after, Some(11));
    }
}
