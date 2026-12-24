import { Empirical, factorLabels, Factor } from './adjustments.service';
import { consolidateBoundaries, estimateEffort, measureBoundary, measureFunction } from './function-points';
import { DataFunction, DataFunctionType, TransactionFunction, TransactionFunctionType } from './functions.service';

function data(type: DataFunctionType, rlrs: number, ders: number): DataFunction {
	return { type, id: type, name: type, description: null, rlrs: Array.from({ length: rlrs }, (_, i) => ({
		name: 'Record ' + i, description: null,
		ders: i === 0 ? Array.from({ length: ders }, (_, j) => ({ name: 'Element ' + j, description: null })) : [],
	})) };
}

function transaction(type: TransactionFunctionType, alrs: number, der_count?: number): TransactionFunction {
	return { type, id: type, name: type, description: null, der_count,
		alrs: Array.from({ length: alrs }, (_, i) => ({ ...data('ALI', 1, 1), id: String(i) })) };
}

const factors = Object.keys(factorLabels).map(factor => ({ factor, influence: 'Average' })) as Factor[];
const empiricals: Empirical[] = [
	{ empirical: 'Productivity', value: 10 }, { empirical: 'Planning', value: 15 },
	{ empirical: 'Coordination', value: 20 }, { empirical: 'Testing', value: 20 }, { empirical: 'Deployment', value: 10 },
];

describe('Function point calculations', () => {
	it('uses every data-function matrix cell with the correct ALI and AIE weights', () => {
		const expected = [[0, 0, 1], [0, 1, 2], [1, 2, 2]];
		for (const type of ['ALI', 'AIE'] as const) {
			const weights = type === 'ALI' ? [7, 10, 15] : [5, 7, 10];
			[1, 2, 6].forEach((rlr, row) => [19, 20, 51].forEach((der, col) => {
				expect(measureFunction(data(type, rlr, der)).points).toBe(weights[expected[row][col]]);
			}));
		}
	});

	it('uses the EE and CE/SE threshold boundaries and weights', () => {
		const expected = [[0, 0, 1], [0, 1, 2], [1, 2, 2]];
		for (const type of ['EE', 'CE', 'SE'] as const) {
			const weights = type === 'SE' ? [4, 5, 7] : [3, 4, 6];
			const alrs = type === 'EE' ? [1, 2, 3] : [1, 2, 4];
			const ders = type === 'EE' ? [4, 5, 16] : [5, 6, 20];
			alrs.forEach((alr, row) => ders.forEach((der, col) => {
				expect(measureFunction(transaction(type, alr, der)).points).toBe(weights[expected[row][col]]);
			}));
		}
		expect(measureFunction(transaction('CE', 3, 19)).points).toBe(4);
		expect(measureFunction(transaction('EE', 0, 1)).points).toBe(3);
	});

	it('counts distinct references and DER names and reports unavailable measurements', () => {
		const file = data('ALI', 2, 20);
		file.rlrs[1].ders.push({ name: 'Element 0', description: null });
		expect(measureFunction(file).derCount).toBe(20);
		expect(measureFunction(data('ALI', 0, 0)).points).toBeNull();
		expect(measureFunction(transaction('EE', 1)).points).toBeNull();
		const entry = transaction('EE', 2, 5);
		entry.alrs.push(entry.alrs[0]);
		expect(measureFunction(entry).referenceCount).toBe(2);
	});

	it('applies the optional multiplier and estimates every additional effort as a percentage of base', () => {
		const boundary = { frontier: 'b', name: 'Boundary', description: null, use_adjustment_factors: true, use_empirical_factors: true };
		const result = measureBoundary(boundary, [data('ALI', 1, 1), transaction('EE', 1, 4)], factors, empiricals);
		expect(result.unadjusted).toBe(10);
		expect(result.multiplier).toBeCloseTo(1.07);
		expect(result.adjusted).toBeCloseTo(10.7);
		expect(result.effort?.base).toBeCloseTo(107);
		expect(result.effort?.planning).toBeCloseTo(16.05);
		expect(result.effort?.total).toBeCloseTo(176.55);
		const disabled = measureBoundary({ ...boundary, use_adjustment_factors: false, use_empirical_factors: false }, [data('ALI', 1, 1)], [], []);
		expect(disabled.adjusted).toBe(7);
		expect(disabled.effort).toBeNull();
		expect(consolidateBoundaries([result, disabled]).adjusted).toBeCloseTo(17.7);
		expect(consolidateBoundaries([result, disabled]).effort).toBeCloseTo(176.55);
	});

	it('does not publish final totals for unmeasured functions or missing enabled factors', () => {
		const boundary = { frontier: 'b', name: 'Boundary', description: null, use_adjustment_factors: true, use_empirical_factors: true };
		const incomplete = measureBoundary(boundary, [data('ALI', 1, 1), transaction('SE', 1)], factors, empiricals);
		expect(incomplete.countedPoints).toBe(7);
		expect(incomplete.incomplete).toBe(1);
		expect(incomplete.adjusted).toBeNull();
		expect(consolidateBoundaries([incomplete]).unadjusted).toBeNull();
		expect(measureBoundary(boundary, [data('ALI', 1, 1)], [], empiricals).adjusted).toBeNull();
		expect(estimateEffort(10, empiricals.slice(1))).toBeNull();
	});
	it('distinguishes development effort and baseline, and counts enhancement changes at the proper weights', () => {
		const boundary = { frontier: 'b', name: 'Boundary', description: null };
		const regular = { ...data('ALI', 1, 1), count_action: 'regular' as const };
		const added = { ...transaction('EE', 1, 4), count_action: 'added' as const };
		const changed = { ...data('AIE', 1, 51), count_action: 'changed' as const, previous_points: 5 };
		const deleted = { ...transaction('SE', 1, 5), count_action: 'deleted' as const };
		const conversion = { ...transaction('CE', 1, 5), count_action: 'conversion' as const };
		const enhancement = measureBoundary(boundary, [regular, added, changed, deleted, conversion], [], [], 'enhancement');
		expect(enhancement.unadjusted).toBe(17);
		expect(enhancement.breakdown?.baselineBefore).toBe(16);
		expect(enhancement.breakdown?.baselineAfter).toBe(17);
		const development = measureBoundary(boundary, [regular, added, conversion], [], [], 'development');
		expect(development.unadjusted).toBe(13);
		expect(development.breakdown?.baselineAfter).toBe(10);
		expect(measureBoundary(boundary, [regular], [], [], 'application').unadjusted).toBe(7);
	});

	it('excludes unchanged functions from enhancement effort while preserving incomplete baseline status', () => {
		const boundary = { frontier: 'b', name: 'Boundary', description: null };
		const unchanged = { ...transaction('CE', 1), count_action: 'regular' as const };
		const added = { ...transaction('EE', 1, 4), count_action: 'added' as const };
		const result = measureBoundary(boundary, [unchanged, added], [], [], 'enhancement');
		expect(result.unadjusted).toBe(3);
		expect(result.breakdown?.baselineAfter).toBeNull();
		expect(result.incomplete).toBe(0);
	});

});
