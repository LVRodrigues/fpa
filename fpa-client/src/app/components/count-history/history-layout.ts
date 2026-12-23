import { FrontierCount } from '../../services/counts.service';

export interface HistoryPoint {
	count: FrontierCount;
	applicationPoints: number | null;
	measuredPoints: number | null;
	previousPoints: number | null;
	variation: number | null;
	x: number;
	y: number;
}

export interface HistoryEdge {
	source: HistoryPoint;
	target: HistoryPoint;
}

const plotRight = 24;
const plotTop = 36;
const plotBottom = 248;
const unknownY = 282;

function applicationSize(count: FrontierCount): number | null {
	return count.count_type === 'application'
		? count.result?.unadjusted ?? null
		: count.result?.breakdown?.baselineAfter ?? null;
}

function dateValue(date: string | null): number {
	return Date.parse(date ?? '') || 0;
}

/** Each finalized measurement occupies a column; connections represent recorded ancestry. */
export function layoutHistory(counts: FrontierCount[]) {
	const finalized = counts.filter(count => count.closed_at);
	const recorded = new Map(finalized.map(count => [count.count_id, count]));
	const depths = new Map<string, number>();
	const depth = (count: FrontierCount): number => {
		const existing = depths.get(count.count_id);
		if (existing !== undefined) return existing;
		depths.set(count.count_id, 0);
		const source = recorded.get(count.source_count ?? '');
		const result = source ? depth(source) + 1 : 0;
		depths.set(count.count_id, result);
		return result;
	};
	const ordered = finalized.sort((a, b) =>
		dateValue(a.closed_at) - dateValue(b.closed_at) ||
		depth(a) - depth(b) ||
		dateValue(a.created_at) - dateValue(b.created_at) ||
		a.count_id.localeCompare(b.count_id),
	);
	const highest = Math.max(1, ...ordered.map(count => applicationSize(count) ?? 0));
	const approximate = highest / 4;
	const magnitude = 10 ** Math.floor(Math.log10(approximate));
	const step = Math.max(1, ([1, 2, 5, 10].find(value => value * magnitude >= approximate) ?? 10) * magnitude);
	const ceiling = Math.ceil(highest / step) * step;
	const plotLeft = Math.max(54, Math.ceil(Math.log10(ceiling + 1)) * 8 + 18);
	const yFor = (points: number) => plotBottom - points / ceiling * (plotBottom - plotTop);
	const width = Math.max(720, plotLeft + ordered.length * 176 + plotRight);
	const columnWidth = (width - plotLeft - plotRight) / Math.max(1, ordered.length);
	const points: HistoryPoint[] = ordered.map((count, index) => {
		const applicationPoints = applicationSize(count);
		const previousPoints = count.count_type === 'enhancement' ? count.result?.breakdown?.baselineBefore ?? null : null;
		return {
			count,
			applicationPoints,
			measuredPoints: count.result?.unadjusted ?? null,
			previousPoints,
			variation: previousPoints === null || applicationPoints === null ? null : applicationPoints - previousPoints,
			x: plotLeft + columnWidth * (index + 0.5),
			y: applicationPoints === null ? unknownY : yFor(applicationPoints),
		};
	});
	const byId = new Map(points.map(point => [point.count.count_id, point]));
	const edges: HistoryEdge[] = points.flatMap(target => {
		const source = byId.get(target.count.source_count ?? '');
		return source ? [{ source, target }] : [];
	});
	const ticks = Array.from({ length: Math.round(ceiling / step) + 1 }, (_, index) => ({ value: index * step, y: yFor(index * step) }));
	return { width, height: 386, plotLeft, plotRight: width - plotRight, plotBottom, unknownY, points, edges, ticks };
}
