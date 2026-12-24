import { BoundaryMeasurement, EffortEstimate } from '../../../services/function-points';
import { barWidth, effortBreakdown, effortComparison, effortGradient, summarizeEffort } from './effort-chart-data';

const effort: EffortEstimate = { productivity: 10, base: 100, planning: 15, coordination: 20, testing: 20, deployment: 10, total: 165 };

function measurement(id: string, enabled: boolean, estimate: EffortEstimate | null): BoundaryMeasurement {
	return {
		boundary: { frontier: id, name: id, description: null, use_empirical_factors: enabled },
		functions: [], incomplete: 0, countedPoints: 0, unadjusted: 0, multiplier: 1, adjusted: 0,
		effort: estimate,
	};
}

describe('Effort chart data', () => {
	it('aggregates the existing effort categories and computes percentages from total hours', () => {
		const result = effortBreakdown([effort, { ...effort, base: 200, planning: 30, coordination: 40, testing: 40, deployment: 20, total: 330 }]);
		expect(result.total).toBe(495);
		expect(result.activities.map(activity => activity.hours)).toEqual([300, 45, 60, 60, 30]);
		expect(result.activities.reduce((sum, activity) => sum + activity.percent, 0)).toBeCloseTo(100);
		expect(effortGradient(result)).toContain('conic-gradient(');
	});

	it('excludes unavailable measurements from charts and distinguishes pending, disabled and zero-hour estimates', () => {
		const zero = { ...effort, base: 0, planning: 0, coordination: 0, testing: 0, deployment: 0, total: 0 };
		const results = [measurement('a', true, effort), measurement('b', true, null), measurement('c', false, null), measurement('d', true, zero)];
		const result = summarizeEffort(results);
		expect(result.estimated).toBe(2);
		expect(result.pending).toBe(1);
		expect(result.disabled).toBe(1);
		expect(result.total).toBe(165);
		const comparison = effortComparison(results);
		expect(comparison.max).toBe(165);
		expect(comparison.rows.map(row => row.breakdown?.total ?? null)).toEqual([165, null, null, 0]);
		expect(comparison.rows[0].breakdown!.activities.reduce((sum, item) => sum + barWidth(item.hours, comparison.max), 0)).toBeCloseTo(100);
		expect(effortGradient(effortBreakdown([zero]))).toBe('var(--mat-sys-surface-container-high)');
		expect(barWidth(0, 0)).toBe(0);
	});

	it('represents an empty or unavailable project without fabricating data', () => {
		expect(summarizeEffort([]).estimated).toBe(0);
		expect(effortComparison([]).rows).toEqual([]);
		expect(summarizeEffort([measurement('a', false, null)]).estimated).toBe(0);
	});
});
