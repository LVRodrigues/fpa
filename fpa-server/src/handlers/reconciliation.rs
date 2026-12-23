//! Compare a measurement with its frozen source baseline. Source identity is independent of copied IDs.
use super::{
    count_results,
    functions::{Function, FunctionData},
};
use crate::{
    error::Error,
    model::{
        frontier_counts, functions,
        prelude::*,
        sea_orm_active_enums::{CountAction, CountType},
    },
};
use sea_orm::{ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

macro_rules! fields {
    ($f:expr, $v:ident => $expression:expr) => {
        match $f {
            Function::ALI($v) => $expression,
            Function::AIE($v) => $expression,
            Function::EE($v) => $expression,
            Function::CE($v) => $expression,
            Function::SE($v) => $expression,
        }
    };
}
fn lineage(record: &Function) -> Option<Uuid> {
    fields!(record, f => f.baseline_function_id)
}
fn classify(
    record: &mut Function,
    id: Uuid,
    source: Option<Uuid>,
    action: CountAction,
    previous: Option<i32>,
) {
    fields!(record, f => { f.id = id; f.baseline_function_id = source; f.count_action = action; f.previous_points = previous; });
}

fn value_id(value: &Value) -> Option<Uuid> {
    value.as_str()?.parse().ok()
}
fn canonical_arrays(value: &mut Value) {
    match value {
        Value::Array(items) => {
            for item in items.iter_mut() {
                canonical_arrays(item);
            }
            items.sort_by_key(|item| item.to_string());
        }
        Value::Object(fields) => {
            fields.remove("description");
            for item in fields.values_mut() {
                canonical_arrays(item);
            }
        }
        _ => (),
    }
}
fn signature(record: &Function, origins: &HashMap<Uuid, Uuid>, include_details: bool) -> Value {
    let mut value = serde_json::to_value(record).expect("function is serializable");
    let fields = value
        .as_object_mut()
        .unwrap()
        .values_mut()
        .next()
        .unwrap()
        .as_object_mut()
        .unwrap();
    for key in [
        "id",
        "name",
        "description",
        "baseline_function_id",
        "count_action",
        "previous_points",
    ] {
        fields.remove(key);
    }
    // Compare logical references by their baseline IDs, not the IDs generated for a copied count.
    if let Some(references) = fields.get_mut("alrs") {
        let ids: Vec<_> = references
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|file| {
                let id = value_id(file.as_object()?.values().next()?.get("id")?)?;
                Some(origins.get(&id).copied().unwrap_or(id))
            })
            .collect();
        *references = serde_json::to_value(ids).unwrap();
    }
    if !include_details {
        fields.remove("der_details");
    }
    if let Some(selected) = fields
        .get_mut("der_details")
        .and_then(|v| v.get_mut("selected"))
        .and_then(Value::as_array_mut)
    {
        for der in selected {
            if let Some(id) = der
                .get("function")
                .and_then(value_id)
                .and_then(|id| origins.get(&id))
            {
                der["function"] = serde_json::to_value(id).unwrap();
            }
        }
    }
    canonical_arrays(&mut value);
    value
}
fn has_details(record: &Function) -> bool {
    match record {
        Function::EE(f) => f.der_details.is_some(),
        Function::CE(f) => f.der_details.is_some(),
        Function::SE(f) => f.der_details.is_some(),
        _ => false,
    }
}
fn remap_references(record: &mut Function, target_ids: &HashMap<Uuid, Uuid>) {
    macro_rules! remap {
        ($f:expr) => {{
            for file in &mut $f.alrs {
                match file {
                    FunctionData::ALI(v) => {
                        let origin = v.id;
                        v.id = *target_ids.get(&origin).unwrap_or(&origin);
                        v.baseline_function_id = Some(origin);
                    }
                    FunctionData::AIE(v) => {
                        let origin = v.id;
                        v.id = *target_ids.get(&origin).unwrap_or(&origin);
                        v.baseline_function_id = Some(origin);
                    }
                }
            }
            if let Some(details) = &mut $f.der_details {
                for der in &mut details.selected {
                    if let Some(id) = target_ids.get(&der.function) {
                        der.function = *id;
                    }
                }
            }
        }};
    }
    match record {
        Function::EE(f) => remap!(f),
        Function::CE(f) => remap!(f),
        Function::SE(f) => remap!(f),
        _ => (),
    }
}

fn remove_deleted_references(record: &mut Function, deleted: &HashSet<Uuid>) {
    macro_rules! remove {
        ($f:expr) => {{
            $f.alrs.retain(|file| {
                let id = match file {
                    FunctionData::ALI(v) => v.id,
                    FunctionData::AIE(v) => v.id,
                };
                !deleted.contains(&id)
            });
            if $f.der_details.as_ref().is_some_and(|details| {
                details
                    .selected
                    .iter()
                    .any(|der| deleted.contains(&der.function))
            }) {
                $f.der_count = None;
            }
        }};
    }
    match record {
        Function::EE(f) => remove!(f),
        Function::CE(f) => remove!(f),
        Function::SE(f) => remove!(f),
        _ => (),
    }
}

/// Create an independent read-only application inventory from the installed functions.
pub fn application_baseline(mut records: Vec<Function>, previous: &[Function]) -> Vec<Function> {
    let excluded: HashSet<_> = records
        .iter()
        .filter(|record| {
            matches!(
                record.metadata().2,
                CountAction::Deleted | CountAction::Conversion
            )
        })
        .map(|record| record.metadata().0)
        .collect();
    records.retain(|record| !excluded.contains(&record.metadata().0));
    let previous_ids: HashMap<_, _> = previous
        .iter()
        .filter_map(|record| lineage(record).map(|id| (id, record.metadata().0)))
        .collect();
    let ids: HashMap<_, _> = records
        .iter()
        .map(|record| {
            let id = record.metadata().0;
            (
                id,
                previous_ids.get(&id).copied().unwrap_or_else(Uuid::now_v7),
            )
        })
        .collect();
    for record in &mut records {
        let origin = record.metadata().0;
        remove_deleted_references(record, &excluded);
        // Retained functions are now part of the installed application.
        classify(
            record,
            ids[&origin],
            Some(origin),
            CountAction::Regular,
            None,
        );
        remap_references(record, &ids);
        macro_rules! installed_references {
            ($f:expr) => {{
                for file in &mut $f.alrs {
                    match file {
                        FunctionData::ALI(v) => {
                            v.count_action = CountAction::Regular;
                            v.previous_points = None;
                        }
                        FunctionData::AIE(v) => {
                            v.count_action = CountAction::Regular;
                            v.previous_points = None;
                        }
                    }
                }
                // A selection referring to a removed file cannot be carried into the inventory.
                if $f.der_details.as_ref().is_some_and(|details| {
                    details
                        .selected
                        .iter()
                        .any(|der| excluded.contains(&der.function))
                }) {
                    $f.der_details = None;
                }
            }};
        }
        match record {
            Function::EE(f) => installed_references!(f),
            Function::CE(f) => installed_references!(f),
            Function::SE(f) => installed_references!(f),
            _ => (),
        }
    }
    records
}

pub fn reconcile(
    source: &[Function],
    mut current: Vec<Function>,
    origins: &HashMap<Uuid, Uuid>,
    previous: &HashMap<Uuid, Option<i32>>,
) -> Vec<Function> {
    let baseline: HashMap<_, _> = source
        .iter()
        .filter(|f| {
            !matches!(
                f.metadata().2,
                CountAction::Deleted | CountAction::Conversion
            )
        })
        .map(|f| (f.metadata().0, f))
        .collect();
    let origins: HashMap<_, _> = current
        .iter()
        .filter_map(|f| {
            let id = f.metadata().0;
            lineage(f)
                .or_else(|| origins.get(&id).copied())
                .filter(|source| baseline.contains_key(source))
                .map(|source| (id, source))
        })
        .collect();
    let target_ids: HashMap<_, _> = origins.iter().map(|(id, source)| (*source, *id)).collect();
    let deleted_files: HashSet<_> = current
        .iter()
        .filter_map(|record| {
            let (id, _, action, kind) = record.metadata();
            (action == CountAction::Deleted
                && matches!(
                    kind,
                    crate::model::sea_orm_active_enums::FunctionType::ALI
                        | crate::model::sea_orm_active_enums::FunctionType::AIE
                ))
            .then_some(id)
        })
        .collect();
    let mut seen = HashSet::new();
    for record in &mut current {
        let (id, _, action, _) = record.metadata();
        if action != CountAction::Deleted {
            remove_deleted_references(record, &deleted_files);
        }
        if let Some(origin) = origins.get(&id).filter(|origin| seen.insert(**origin)) {
            let original = baseline[origin];
            if action == CountAction::Deleted {
                *record = original.clone();
                classify(record, id, Some(*origin), CountAction::Deleted, None);
                remap_references(record, &target_ids);
            } else {
                let details = has_details(record) && has_details(original);
                let changed = action == CountAction::Changed
                    || signature(original, &HashMap::new(), details)
                        != signature(record, &origins, details);
                let points = if changed {
                    previous
                        .get(origin)
                        .copied()
                        .unwrap_or_else(|| count_results::function_result(original).points)
                } else {
                    None
                };
                classify(
                    record,
                    id,
                    Some(*origin),
                    if changed {
                        CountAction::Changed
                    } else {
                        CountAction::Regular
                    },
                    points,
                );
            }
        } else {
            classify(
                record,
                id,
                None,
                if action == CountAction::Conversion {
                    CountAction::Conversion
                } else {
                    CountAction::Added
                },
                None,
            );
        }
    }
    // Missing functions are measured using their frozen baseline definition, not recalculated from surviving files.
    for original in source {
        let (id, _, action, _) = original.metadata();
        if seen.contains(&id) || matches!(action, CountAction::Deleted | CountAction::Conversion) {
            continue;
        }
        let mut deleted = original.clone();
        classify(&mut deleted, id, Some(id), CountAction::Deleted, None);
        remap_references(&mut deleted, &target_ids);
        current.push(deleted);
    }
    current
}

pub async fn effective(
    count: &frontier_counts::Model,
    records: Vec<Function>,
    db: &DatabaseTransaction,
) -> Result<Vec<Function>, Error> {
    if count.count_type != CountType::Enhancement || count.source_count.is_none() {
        return Ok(records);
    }
    let source = frontier_counts::Entity::find_by_id(count.source_count.unwrap())
        .filter(frontier_counts::Column::Frontier.eq(count.frontier))
        .one(db)
        .await?
        .ok_or(Error::CountMetadataInvalid)?;
    let baseline: Vec<Function> =
        serde_json::from_value(source.frozen_functions.ok_or(Error::CountMetadataInvalid)?)
            .map_err(|_| Error::DatabaseTransaction)?;
    let previous: HashMap<Uuid, Option<i32>> = source
        .result
        .as_ref()
        .and_then(|r| r.get("functions"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|f| {
            Some((
                value_id(f.get("id")?)?,
                f.get("points")
                    .and_then(Value::as_i64)
                    .and_then(|value| i32::try_from(value).ok()),
            ))
        })
        .collect();
    let origins = Functions::find()
        .filter(functions::Column::CountId.eq(count.count_id))
        .all(db)
        .await?
        .into_iter()
        .filter_map(|f| f.baseline_function_id.map(|origin| (f.function, origin)))
        .collect();
    Ok(reconcile(&baseline, records, &origins, &previous))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::functions::{
        DER, FunctionAIE, FunctionALI, FunctionCE, FunctionEE, FunctionSE, RLR,
    };
    use crate::model::sea_orm_active_enums::FunctionType;

    #[test]
    fn derives_added_changed_and_deleted_from_original_baseline() {
        let ids: Vec<_> = (0..9).map(|_| Uuid::now_v7()).collect();
        let data = |id, name: &str| FunctionALI {
            id,
            baseline_function_id: None,
            name: name.into(),
            description: None,
            count_action: CountAction::Regular,
            previous_points: None,
            rlrs: vec![RLR {
                name: "Record".into(),
                description: None,
                ders: vec![DER {
                    name: "Field".into(),
                    description: None,
                    logical_key: None,
                }],
            }],
        };
        let ali = data(ids[0], "Internal");
        let aie = FunctionAIE {
            id: ids[1],
            baseline_function_id: None,
            name: "External".into(),
            description: None,
            count_action: CountAction::Regular,
            previous_points: None,
            rlrs: ali.rlrs.clone(),
        };
        let ce = FunctionCE {
            id: ids[2],
            baseline_function_id: None,
            name: "Query".into(),
            description: None,
            count_action: CountAction::Regular,
            previous_points: None,
            alrs: vec![FunctionData::AIE(aie.clone())],
            der_count: Some(2),
            der_details: None,
        };
        let ee = FunctionEE {
            id: ids[3],
            baseline_function_id: None,
            name: "Input".into(),
            description: None,
            count_action: CountAction::Regular,
            previous_points: None,
            alrs: vec![FunctionData::ALI(ali.clone())],
            der_count: Some(3),
            der_details: None,
        };
        let se = FunctionSE {
            id: ids[4],
            baseline_function_id: None,
            name: "Output".into(),
            description: None,
            count_action: CountAction::Regular,
            previous_points: None,
            alrs: vec![
                FunctionData::ALI(ali.clone()),
                FunctionData::AIE(aie.clone()),
            ],
            der_count: Some(5),
            der_details: None,
        };
        let source = vec![
            Function::ALI(ali.clone()),
            Function::AIE(aie),
            Function::CE(ce.clone()),
            Function::EE(ee.clone()),
            Function::SE(se),
        ];
        let new_ali = FunctionALI {
            id: ids[5],
            baseline_function_id: Some(ids[0]),
            name: "Internal renamed".into(),
            ..ali
        };
        let new_ce = FunctionCE {
            id: ids[6],
            baseline_function_id: Some(ids[2]),
            alrs: vec![FunctionData::ALI(new_ali.clone())],
            ..ce
        };
        let new_ee = FunctionEE {
            id: ids[7],
            baseline_function_id: Some(ids[3]),
            alrs: vec![FunctionData::ALI(new_ali.clone())],
            ..ee
        };
        let result = reconcile(
            &source,
            vec![
                Function::ALI(new_ali),
                Function::CE(new_ce),
                Function::EE(new_ee),
                Function::ALI(data(ids[8], "New")),
            ],
            &HashMap::new(),
            &HashMap::new(),
        );
        let found = |id| result.iter().find(|f| f.metadata().0 == id).unwrap();
        assert_eq!(found(ids[5]).metadata().2, CountAction::Regular);
        assert_eq!(found(ids[7]).metadata().2, CountAction::Regular);
        assert_eq!(found(ids[6]).metadata().2, CountAction::Changed);
        assert_eq!(found(ids[8]).metadata().2, CountAction::Added);
        assert_eq!(found(ids[1]).metadata().2, CountAction::Deleted);
        assert_eq!(found(ids[4]).metadata().2, CountAction::Deleted);
        assert_eq!(found(ids[4]).metadata().3, FunctionType::SE);
        if let Function::CE(f) = found(ids[6]) {
            assert_eq!(f.previous_points, Some(3));
        } else {
            panic!("wrong type");
        }

        // Inventory carries the installed version, while the delivery retains its operations.
        let mut delivery = result;
        let mut conversion = data(Uuid::now_v7(), "Migration");
        conversion.count_action = CountAction::Conversion;
        delivery.push(Function::ALI(conversion));
        let baseline = application_baseline(delivery.clone(), &[]);
        assert_eq!(baseline.len(), 4);
        assert!(
            baseline
                .iter()
                .all(|f| f.metadata().2 == CountAction::Regular)
        );
        assert_eq!(
            baseline
                .iter()
                .map(|f| count_results::function_result(f).points.unwrap())
                .sum::<i32>(),
            20
        );
        let internal = baseline
            .iter()
            .find(|f| lineage(f) == Some(ids[5]))
            .unwrap()
            .metadata()
            .0;
        let query = baseline
            .iter()
            .find(|f| lineage(f) == Some(ids[6]))
            .unwrap();
        if let Function::CE(f) = query {
            assert_eq!(f.previous_points, None);
            assert!(matches!(&f.alrs[0], FunctionData::ALI(file) if file.id == internal));
        } else {
            panic!("wrong type");
        }
        let regenerated = application_baseline(delivery, &baseline);
        assert_eq!(
            serde_json::to_value(regenerated).unwrap(),
            serde_json::to_value(baseline).unwrap()
        );
    }
}
