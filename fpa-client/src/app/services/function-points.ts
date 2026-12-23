import { Empirical, Factor, influences } from './adjustments.service';
import { Boundary } from './boundaries.service';
import { CountAction, countActionLabels, FunctionRecord, FunctionType, isDataFunction } from './functions.service';
import type { CountType } from './projects.service';
import type { FrontierCount } from './counts.service';

export type Complexity = 'low' | 'average' | 'high';
export const complexityLabels: Record<Complexity, string> = {
	low: $localize`:@@complexityLow:Low`,
	average: $localize`:@@complexityAverage:Average`,
	high: $localize`:@@complexityHigh:High`,
};

export const functionWeights: Record<FunctionType, Record<Complexity, number>> = {
	ALI: { low: 7, average: 10, high: 15 },
	AIE: { low: 5, average: 7, high: 10 },
	EE: { low: 3, average: 4, high: 6 },
	CE: { low: 3, average: 4, high: 6 },
	SE: { low: 4, average: 5, high: 7 },
};

const matrix: Complexity[][] = [
	['low', 'low', 'average'],
	['low', 'average', 'high'],
	['average', 'high', 'high'],
];

export interface FunctionMeasurement {
	function: FunctionRecord;
	derCount: number | null;
	referenceCount: number;
	complexity: Complexity | null;
	points: number | null;
}

export function measureFunction(record: FunctionRecord): FunctionMeasurement {
	const data = isDataFunction(record);
	const referenceCount = data ? record.rlrs.length : new Set(record.alrs.map(item => item.id)).size;
	// A DER is unique within the function even if it appears in more than one RLR.
	const derCount = data ? new Set(record.rlrs.flatMap(rlr => rlr.ders.map(der => der.name.trim().toLowerCase()))).size : record.der_count ?? null;
	if (derCount === null || !Number.isInteger(derCount) || derCount < 1 || (data && referenceCount < 1)) {
		return { function: record, derCount, referenceCount, complexity: null, points: null };
	}
	let row: number;
	let column: number;
	if (data) {
		row = referenceCount <= 1 ? 0 : referenceCount <= 5 ? 1 : 2;
		column = derCount <= 19 ? 0 : derCount <= 50 ? 1 : 2;
	} else if (record.type === 'EE') {
		row = referenceCount <= 1 ? 0 : referenceCount === 2 ? 1 : 2;
		column = derCount <= 4 ? 0 : derCount <= 15 ? 1 : 2;
	} else {
		row = referenceCount <= 1 ? 0 : referenceCount <= 3 ? 1 : 2;
		column = derCount <= 5 ? 0 : derCount <= 19 ? 1 : 2;
	}
	const complexity = matrix[row][column];
	return { function: record, derCount, referenceCount, complexity, points: functionWeights[record.type][complexity] };
}

export function adjustmentMultiplier(enabled: boolean, factors: Factor[]): number | null {
	if (!enabled) return 1;
	if (new Set(factors.map(factor => factor.factor)).size !== 14 || factors.length !== 14 || factors.some(factor => !influences.includes(factor.influence))) return null;
	const total = factors.reduce((sum, factor) => sum + influences.indexOf(factor.influence), 0);
	return (65 + total) / 100;
}

export interface EffortEstimate {
	productivity: number;
	base: number;
	planning: number;
	coordination: number;
	testing: number;
	deployment: number;
	total: number;
}

export interface CountBreakdown {
	regular: number | null;
	added: number | null;
	changed: number | null;
	deleted: number | null;
	conversion: number | null;
	baselineBefore: number | null;
	baselineAfter: number | null;
}

export const countBreakdownLabels: Record<keyof CountBreakdown, string> = {
	...countActionLabels,
	baselineBefore: $localize`:@@baselineBefore:Registered baseline before`,
	baselineAfter: $localize`:@@baselineAfter:Registered baseline after`,
};

export function countBreakdownKeys(type: CountType): (keyof CountBreakdown)[] {
	if (type === 'application') return [];
	if (type === 'development') return ['regular', 'added', 'conversion', 'baselineAfter'];
	return ['regular', 'added', 'changed', 'deleted', 'conversion', 'baselineBefore', 'baselineAfter'];
}

export function countContribution(item: FunctionMeasurement, type: CountType): number | null {
	const action = item.function.count_action ?? 'regular';
	if (type === 'application') return action === 'regular' ? item.points : 0;
	if (type === 'development') return action === 'regular' || action === 'added' || action === 'conversion' ? item.points : 0;
	return action === 'regular' ? 0 : item.points;
}

function total(values: (number | null)[]): number | null {
	return values.some(value => value === null) ? null : values.reduce<number>((sum, value) => sum + (value ?? 0), 0);
}

function countBreakdown(functions: FunctionMeasurement[], type: CountType): CountBreakdown {
	const byAction = (action: CountAction) => total(functions.filter(item => (item.function.count_action ?? 'regular') === action).map(item => item.points));
	const regular = byAction('regular');
	const added = byAction('added');
	const changed = byAction('changed');
	const deleted = byAction('deleted');
	const conversion = byAction('conversion');
	const previous = total(functions.filter(item => item.function.count_action === 'changed').map(item => item.function.previous_points ?? null));
	return { regular, added, changed, deleted, conversion,
		baselineBefore: type === 'enhancement' ? total([regular, previous, deleted]) : null,
		baselineAfter: type === 'enhancement' ? total([regular, added, changed]) : type === 'development' ? total([regular, added]) : regular,
	};
}

export interface BoundaryMeasurement {
	boundary: Boundary;
	countType?: CountType;
	count?: FrontierCount;
	breakdown?: CountBreakdown;
	functions: FunctionMeasurement[];
	incomplete: number;
	countedPoints: number;
	unadjusted: number | null;
	multiplier: number | null;
	adjusted: number | null;
	effort: EffortEstimate | null;
}

export function estimateEffort(points: number, empiricals: Empirical[]): EffortEstimate | null {
	const values = new Map(empiricals.map(item => [item.empirical, item.value]));
	const productivity = values.get('Productivity');
	const planning = values.get('Planning');
	const coordination = values.get('Coordination');
	const testing = values.get('Testing');
	const deployment = values.get('Deployment');
	if (productivity === undefined || !Number.isInteger(productivity) || productivity < 1 || productivity > 50 ||
		planning === undefined || coordination === undefined || testing === undefined || deployment === undefined ||
		[planning, coordination, testing, deployment].some(value => !Number.isInteger(value) || value < 0 || value > 100)) return null;
	const base = points * productivity;
	const result = { productivity, base, planning: base * planning / 100, coordination: base * coordination / 100,
		testing: base * testing / 100, deployment: base * deployment / 100 };
	return { ...result, total: base + result.planning + result.coordination + result.testing + result.deployment };
}

export function measureBoundary(boundary: Boundary, records: FunctionRecord[], factors: Factor[], empiricals: Empirical[], countType: CountType = 'application'): BoundaryMeasurement {
	const functions = records.map(measureFunction);
	const contributions = functions.map(item => countContribution(item, countType));
	const incomplete = contributions.filter(points => points === null).length;
	const countedPoints = contributions.reduce<number>((sum, points) => sum + (points ?? 0), 0);
	const unadjusted = incomplete ? null : countedPoints;
	const multiplier = adjustmentMultiplier(!!boundary.use_adjustment_factors, factors);
	const adjusted = unadjusted === null || multiplier === null ? null : unadjusted * multiplier;
	const effort = boundary.use_empirical_factors && adjusted !== null ? estimateEffort(adjusted, empiricals) : null;
	return { boundary, countType, breakdown: countBreakdown(functions, countType), functions, incomplete, countedPoints, unadjusted, adjusted, multiplier, effort };
}

export function consolidateBoundaries(boundaries: BoundaryMeasurement[]) {
	const aggregate = (key: keyof CountBreakdown) => total(boundaries.map(item => item.breakdown?.[key] ?? null));
	const breakdown: CountBreakdown = { regular: aggregate('regular'), added: aggregate('added'), changed: aggregate('changed'), deleted: aggregate('deleted'), conversion: aggregate('conversion'), baselineBefore: aggregate('baselineBefore'), baselineAfter: aggregate('baselineAfter') };
	const unadjusted = boundaries.every(item => item.unadjusted !== null)
		? boundaries.reduce((sum, item) => sum + item.unadjusted!, 0) : null;
	const adjusted = boundaries.every(item => item.adjusted !== null)
		? boundaries.reduce((sum, item) => sum + item.adjusted!, 0) : null;
	const effortBoundaries = boundaries.filter(item => item.boundary.use_empirical_factors);
	const effort = effortBoundaries.length && effortBoundaries.every(item => item.effort !== null)
		? effortBoundaries.reduce((sum, item) => sum + item.effort!.total, 0) : null;
	return { unadjusted, adjusted, effort, breakdown, effortBoundaries: effortBoundaries.length,
		incomplete: boundaries.reduce((sum, item) => sum + item.incomplete, 0),
		countedPoints: boundaries.reduce((sum, item) => sum + item.countedPoints, 0) };
}
