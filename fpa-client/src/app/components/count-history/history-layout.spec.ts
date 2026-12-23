import { FinalCountResult, FrontierCount } from '../../services/counts.service';
import { layoutHistory } from './history-layout';

function count(id: string, type: FrontierCount['count_type'], date: string, measured: number | null, after: number | null, before: number | null = null, source?: string): FrontierCount {
	const result: FinalCountResult = {
		functions: [], incomplete: 0, countedPoints: measured ?? 0, unadjusted: measured, multiplier: 1, adjusted: measured, effort: null,
		breakdown: { regular: 0, added: 0, changed: 0, deleted: 0, conversion: 0, baselineBefore: before, baselineAfter: after },
	};
	return {
		count_id: id, frontier: 'boundary', name: id, stage: '', count_type: type, source_count: source,
		created_at: date, closed_at: date, use_adjustment_factors: false, use_empirical_factors: false, result,
	};
}

describe('layoutHistory', () => {
	it('plots installed size rather than effort scope and preserves actual source links', () => {
		const delivery = count('delivery', 'development', '2026-01-01T00:00:00Z', 26, 22);
		const initial = { ...count('initial', 'application', delivery.closed_at!, 22, 22, null, 'delivery'), generated_application: true };
		const change = count('change', 'enhancement', '2026-02-01T00:00:00Z', 12, 13, 22, 'initial');
		const updated = { ...count('updated', 'application', change.closed_at!, 13, 13, null, 'change'), generated_application: true };
		const branch = count('branch', 'enhancement', '2026-03-01T00:00:00Z', 7, 29, 22, 'initial');
		const draft = { ...count('draft', 'enhancement', '2026-04-01T00:00:00Z', 9, 38, 29, 'branch'), closed_at: null };
		const layout = layoutHistory([branch, updated, initial, change, draft, delivery]);
		expect(layout.points.map(point => point.count.count_id)).toEqual(['delivery', 'initial', 'change', 'updated', 'branch']);
		expect(layout.points.map(point => point.applicationPoints)).toEqual([22, 22, 13, 13, 29]);
		expect(layout.points[2].measuredPoints).toBe(12);
		expect(layout.points[2].variation).toBe(-9);
		expect(layout.points[4].variation).toBe(7);
		expect(layout.points[2].y).toBeGreaterThan(layout.points[1].y);
		expect(layout.edges.map(edge => [edge.source.count.count_id, edge.target.count.count_id])).toEqual([
			['delivery', 'initial'], ['initial', 'change'], ['change', 'updated'], ['initial', 'branch'],
		]);
	});

	it('retains a zero baseline and represents unavailable size without calculating a false variation', () => {
		const empty = count('empty', 'application', '2026-01-01T00:00:00Z', 0, 0);
		const incomplete = count('incomplete', 'enhancement', '2026-02-01T00:00:00Z', null, null, 0, 'empty');
		const layout = layoutHistory([incomplete, empty]);
		expect(layout.points[0].applicationPoints).toBe(0);
		expect(layout.points[0].y).toBe(layout.plotBottom);
		expect(layout.points[1].applicationPoints).toBeNull();
		expect(layout.points[1].variation).toBeNull();
		expect(layout.points[1].y).toBe(layout.unknownY);
		expect(layoutHistory([]).points).toEqual([]);
	});
});
