import { empiricalLabels } from '../../../services/adjustments.service';
import { BoundaryMeasurement, EffortEstimate } from '../../../services/function-points';

const activities = [
	{ key: 'base', label: $localize`:@@effortDevelopment:Development (base)`, color: '#795900' },
	{ key: 'planning', label: empiricalLabels.Planning, color: '#28618e' },
	{ key: 'coordination', label: empiricalLabels.Coordination, color: '#14695e' },
	{ key: 'testing', label: empiricalLabels.Testing, color: '#70439e' },
	{ key: 'deployment', label: empiricalLabels.Deployment, color: '#a14423' },
] as const;

export function effortBreakdown(estimates: EffortEstimate[]) {
	const total = estimates.reduce((sum, estimate) => sum + estimate.total, 0);
	return {
		total,
		activities: activities.map(activity => {
			const hours = estimates.reduce((sum, estimate) => sum + estimate[activity.key], 0);
			return { ...activity, hours, percent: total > 0 ? hours / total * 100 : 0 };
		}),
	};
}

export function summarizeEffort(measurements: BoundaryMeasurement[]) {
	const estimates = measurements.flatMap(result => result.effort === null ? [] : [result.effort]);
	return {
		...effortBreakdown(estimates),
		estimated: estimates.length,
		pending: measurements.filter(result => result.boundary.use_empirical_factors && result.effort === null).length,
		disabled: measurements.filter(result => !result.boundary.use_empirical_factors).length,
	};
}

export function effortGradient(breakdown: ReturnType<typeof effortBreakdown>): string {
	if (breakdown.total <= 0) return 'var(--mat-sys-surface-container-high)';
	let start = 0;
	const stops = breakdown.activities.filter(activity => activity.hours > 0).map(activity => {
		const end = Math.min(100, start + activity.percent);
		const segment = `${activity.color} ${start}% ${end}%`;
		start = end;
		return segment;
	});
	return `conic-gradient(${stops.join(', ')})`;
}

export function effortComparison(measurements: BoundaryMeasurement[]) {
	const max = Math.max(0, ...measurements.map(result => result.effort?.total ?? 0));
	return {
		max,
		rows: measurements.map(result => ({
			boundary: result.boundary,
			breakdown: result.effort === null ? null : effortBreakdown([result.effort]),
		})),
	};
}

export function barWidth(hours: number, max: number): number {
	return max > 0 ? hours / max * 100 : 0;
}
