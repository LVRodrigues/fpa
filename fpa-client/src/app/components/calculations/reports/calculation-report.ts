import type { Content, TableCell, TDocumentDefinitions } from 'pdfmake/interfaces';
import { APP_AUTHOR, APP_TITLE } from '../../../app-identity';
import { empiricalLabels } from '../../../services/adjustments.service';
import type { Boundary } from '../../../services/boundaries.service';
import { BoundaryMeasurement, complexityLabels, consolidateBoundaries, CountBreakdown, countBreakdownKeys, countBreakdownLabels, countContribution } from '../../../services/function-points';
import { CountType, countTypeLabels, Project } from '../../../services/projects.service';
import { countName, countStage } from '../../../services/counts.service';
import { countActionLabels } from '../../../services/functions.service';
import { barWidth, effortBreakdown, effortComparison, summarizeEffort } from '../effort-charts/effort-chart-data';

export interface CalculationReportData {
	project: Project;
	boundary?: Boundary;
	measurements: BoundaryMeasurement[];
	countType?: CountType;
}

export interface ReportImages {
	appLogo: string;
	companyLogo: string;
	companyName: string;
}

const labels = {
	projectReport: $localize`:@@pdfProjectReport:Project report`,
	boundaryReport: $localize`:@@pdfBoundaryReport:Boundary report`,
	project: $localize`:@@projectName:Project`,
	boundary: $localize`:@@graphBoundaryFilter:Boundary`,
	generated: $localize`:@@pdfGeneratedAt:Generated on`,
	summary: $localize`:@@pdfSummary:Calculation summary`,
	unadjusted: $localize`:@@unadjustedPoints:Unadjusted function points`,
	adjusted: $localize`:@@adjustedPoints:Adjusted function points`,
	multiplier: $localize`:@@adjustmentMultiplier:Applied adjustment multiplier`,
	effort: $localize`:@@estimatedEffort:Estimated effort (hours)`,
	effortAnalysis: $localize`:@@effortChartsTitle:Effort analysis`,
	effortBreakdown: $localize`:@@effortBreakdown:Effort breakdown`,
	effortByBoundary: $localize`:@@effortBoundaryComparison:Effort by boundary`,
	activity: $localize`:@@pdfActivity:Activity`,
	hours: $localize`:@@pdfHours:Hours`,
	share: $localize`:@@pdfShare:Share`,
	productivity: $localize`:@@productivityHoursPerPoint:Productivity (hours/FP)`,
	pending: $localize`:@@effortEstimatePending:Pending estimate`,
	disabled: $localize`:@@effortEstimateDisabled:Effort disabled`,
	noEstimate: $localize`:@@effortChartNoEstimate:No effort estimate is available for this selection.`,
	missingFactors: $localize`:@@missingAdjustmentFactors:Complete the methodological factors to calculate adjusted points.`,
	missingEmpiricals: $localize`:@@missingEmpiricalFactors:Complete the empirical factors to estimate effort.`,
	functions: $localize`:@@functionMeasurements:Function measurements`,
	function: $localize`:@@menuFunction:Function`,
	type: $localize`:@@functionType:Function type`,
	complexity: $localize`:@@complexityTitle:Complexity`,
	points: $localize`:@@functionPoints:Function points`,
	noFunctions: $localize`:@@noFunctions:No functions in this boundary yet.`,
	noBoundaries: $localize`:@@noBoundaries:No boundaries in this project yet.`,
};

const GOLD = '#795900';
const BRAND_GOLD = '#d7a41f';
const INK = '#2c292a';
const MUTED = '#5a5a5a';
const LINE = '#d9d9d9';
const TABLE_HEADER = '#f7eea5';
const METRIC_SURFACE = '#f3f3f3';
const PAPER_WIDTH = 515;

function reportTitle(data: CalculationReportData): string {
	return data.boundary ? labels.boundaryReport : labels.projectReport;
}

function safeFilename(value: string): string {
	return value.replace(/[<>:"/\\|?*\u0000-\u001f]/g, '-').replace(/[. ]+$/g, '').trim().slice(0, 100) || 'FPA';
}

export function reportFilename(data: CalculationReportData): string {
	const prefix = data.boundary ? $localize`:@@pdfBoundaryFilename:boundary-report` : $localize`:@@pdfProjectFilename:project-report`;
	const count = data.measurements[0]?.count;
	const scope = data.boundary ? data.project.name + ' - ' + data.boundary.name : data.project.name;
	const names = count ? scope + ' - ' + (data.boundary ? countName(count) : `${countTypeLabels[count.count_type]} - ${countStage(count)}`) : scope;
	return `${prefix} - ${safeFilename(names)}.pdf`;
}

function table(headers: string[], widths: (number | '*' | 'auto')[], rows: TableCell[][]): Content {
	return {
		table: {
			headerRows: 1, widths, keepWithHeaderRows: rows.length ? 1 : 0,
			body: [headers.map(text => ({ text, style: 'tableHeader', fillColor: TABLE_HEADER })), ...rows],
		},
		layout: 'lightHorizontalLines',
		margin: [0, 4, 0, 12],
	};
}

function countDetails(type: CountType, breakdown: CountBreakdown): Content[] {
	const keys = countBreakdownKeys(type);
	return keys.length ? [heading($localize`:@@countBreakdown:Count breakdown`), table([$localize`:@@countAction:Function action`, $localize`:@@functionPoints:Function points`], ['*', 90], keys.map(key => [countBreakdownLabels[key], { text: breakdown[key]?.toString() ?? '—', alignment: 'right' }]))] : [];
}

function heading(text: string): Content {
	return { text, style: 'section' };
}

function metricRow(values: { label: string; value: string }[]): Content {
	return {
		table: { widths: values.map(() => '*'), body: [values.map(item => ({
			stack: [
				{ text: item.label, color: MUTED, fontSize: 9, margin: [0, 0, 0, 5] },
				{ text: item.value, fontSize: 17, bold: true, color: GOLD },
			],
			fillColor: METRIC_SURFACE, margin: [6, 7, 6, 7],
		}))] },
		layout: 'noBorders',
		margin: [0, 6, 0, 10],
	};
}

function partialMeasurement(incomplete: number, countedPoints: number): string {
	return $localize`:@@pdfIncompleteMeasurement:${incomplete}:incomplete: functions need DER or RLR information. ${countedPoints}:points: function points have been counted so far.`;
}

function coverage(estimated: number, count: number, pending: number, disabled: number): string {
	return $localize`:@@pdfEffortCoverage:Estimates available for ${estimated}:estimated: of ${count}:count: boundaries. Pending (${pending}:pending:) and disabled (${disabled}:disabled:).`;
}

function bar(segments: { color: string; hours: number }[], max: number, width: number): Content {
	let x = 0;
	const canvas: { type: 'rect'; x: number; y: number; w: number; h: number; color: string; lineWidth: number }[] = [
		{ type: 'rect', x: 0, y: 0, w: width, h: 9, color: LINE, lineWidth: 0 },
	];
	for (const segment of segments) {
		const length = Math.min(width - x, width * barWidth(segment.hours, max) / 100);
		if (length > 0) canvas.push({ type: 'rect', x, y: 0, w: length, h: 9, color: segment.color, lineWidth: 0 });
		x += length;
	}
	return { canvas, margin: [0, 3, 0, 3] };
}

function donut(breakdown: ReturnType<typeof effortBreakdown>): Content {
	const radius = 47;
	const circumference = 2 * Math.PI * radius;
	let offset = 0;
	const segments = breakdown.activities.filter(activity => activity.hours > 0).map(activity => {
		const length = circumference * activity.percent / 100;
		const circle = `<circle cx="64" cy="64" r="${radius}" fill="none" stroke="${activity.color}" stroke-width="21" stroke-dasharray="${length} ${circumference}" stroke-dashoffset="${-offset}" transform="rotate(-90 64 64)"/>`;
		offset += length;
		return circle;
	});
	return {
		svg: `<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128"><circle cx="64" cy="64" r="${radius}" fill="none" stroke="${LINE}" stroke-width="21"/>${segments.join('')}</svg>`,
		width: 110, alignment: 'center',
	};
}

export function buildCalculationReport(data: CalculationReportData, locale: string, reportImages: ReportImages, generated = new Date()): TDocumentDefinitions {
	const language = locale === 'pt' ? 'pt-BR' : locale;
	const decimal = new Intl.NumberFormat(language, { maximumFractionDigits: 2 });
	const ratio = new Intl.NumberFormat(language, { minimumFractionDigits: 2, maximumFractionDigits: 2 });
	const percent = new Intl.NumberFormat(language, { style: 'percent', maximumFractionDigits: 1 });
	const date = new Intl.DateTimeFormat(language, { dateStyle: 'medium', timeStyle: 'short' }).format(generated);
	const number = (value: number | null) => value === null ? '—' : decimal.format(value);
	const multiplier = (value: number | null) => value === null ? '—' : ratio.format(value);
	const summary = consolidateBoundaries(data.measurements);
	const countType = data.countType ?? data.measurements[0]?.countType ?? data.project.count_type ?? 'application';
	const selectedCount = data.measurements[0]?.count;
	const countDetailsText = (result: BoundaryMeasurement) => result.count ? `${$localize`:@@countName:Count name`}: ${countName(result.count)} · ${$localize`:@@countStage:Stage`}: ${countStage(result.count)} · ${new Intl.DateTimeFormat(language, { dateStyle: 'medium' }).format(new Date(result.count.created_at))}` : '';
	const title = reportTitle(data);
	const content: Content[] = [
		{ text: title, style: 'title' },
		{ text: `${labels.project}: ${data.project.name}`, style: 'identity' },
		{ text: `${$localize`:@@countType:Count type`}: ${countTypeLabels[countType]}`, style: 'caption' },
	];
	if (data.project.description) content.push({ text: data.project.description, color: MUTED, margin: [0, 0, 0, 5] });
	if (data.boundary) {
		content.push({ text: `${labels.boundary}: ${data.boundary.name}`, style: 'identity' });
		if (data.boundary.description) content.push({ text: data.boundary.description, color: MUTED });
	}
	if (selectedCount) {
		content.push({ text: data.boundary ? countDetailsText(data.measurements[0]) : `${$localize`:@@countStage:Stage`}: ${countStage(selectedCount)}`, style: 'identity' });
	}
	content.push({ text: `${labels.generated}: ${date}`, style: 'caption', margin: [0, 5, 0, 12] });
	content.push(heading(labels.summary));
	const metrics = [
		{ label: labels.unadjusted, value: number(summary.unadjusted) },
		{ label: labels.adjusted, value: number(summary.adjusted) },
		{ label: labels.effort, value: number(summary.effort) },
	];
	if (data.boundary && data.measurements[0]) {
		metrics.splice(1, 0, { label: labels.multiplier, value: multiplier(data.measurements[0].multiplier) });
	}
	content.push(metricRow(metrics));
	content.push(...countDetails(countType, summary.breakdown));
	if (countType !== 'application') content.push({ text: $localize`:@@registeredBaselineHelp:Baseline totals represent the functions registered in this scope, including unchanged functions where applicable.`, style: 'caption' });
	if (summary.incomplete) content.push({ text: partialMeasurement(summary.incomplete, summary.countedPoints), style: 'notice' });

	const effort = summarizeEffort(data.measurements);
	if (effort.estimated) {
		content.push(heading(labels.effortAnalysis));
		content.push({ text: coverage(effort.estimated, data.measurements.length, effort.pending, effort.disabled), style: 'caption' });
		const activityRows: TableCell[][] = effort.activities.map(activity => [
			{ text: activity.label, color: activity.color, bold: true },
			{ text: number(activity.hours), alignment: 'right' },
			{ text: percent.format(activity.percent / 100), alignment: 'right' },
			bar([activity], Math.max(...effort.activities.map(item => item.hours)), 65),
		]);
		content.push({
			columns: [
				{ width: 124, stack: [donut(effort), { text: number(effort.total) + ' h', bold: true, alignment: 'center', margin: [0, 3, 0, 0] }] },
				{ width: '*', stack: [table([labels.activity, labels.hours, labels.share, ''], ['*', 43, 59, 65], activityRows)] },
			],
			columnGap: 8, margin: [0, 8, 0, 6],
		});
	} else if (data.measurements.length) {
		content.push({ text: labels.noEstimate, style: 'notice' });
	}

	if (!data.boundary && data.measurements.length) {
		const comparison = effortComparison(data.measurements);
		content.push(heading(labels.effortByBoundary));
		const rows: TableCell[][] = comparison.rows.map(row => [
			row.boundary.name,
			row.breakdown ? bar(row.breakdown.activities, comparison.max, 180) : { text: row.boundary.use_empirical_factors ? labels.pending : labels.disabled, color: MUTED },
			{ text: row.breakdown ? number(row.breakdown.total) : '—', alignment: 'right' },
		]);
		content.push(table([labels.boundary, labels.effortBreakdown, labels.hours], ['*', 192, 55], rows));
	}

	for (const result of data.measurements) {
		if (!data.boundary) {
			content.push({ text: result.boundary.name, style: 'title', pageBreak: 'before' });
			if (result.count) content.push({ text: countDetailsText(result), style: 'identity' });
			if (result.boundary.description) content.push({ text: result.boundary.description, color: MUTED, margin: [0, 0, 0, 8] });
			content.push(metricRow([
				{ label: labels.unadjusted, value: number(result.unadjusted) },
				{ label: labels.multiplier, value: multiplier(result.multiplier) },
				{ label: labels.adjusted, value: number(result.adjusted) },
				{ label: labels.effort, value: number(result.effort?.total ?? null) },
			]));
			if (result.breakdown) content.push(...countDetails(countType, result.breakdown));
			if (result.incomplete) content.push({ text: partialMeasurement(result.incomplete, result.countedPoints), style: 'notice' });
		}
		if (result.count?.reconciled_at && result.count.original_result) {
			const original = result.count.original_result.unadjusted;
			content.push({ text: $localize`:@@pdfReconciledOriginalResult:Reconciled with the baseline. Original recorded value: ${number(original)}:points: FP.`, style: 'notice' });
		}
		if (result.multiplier === null) content.push({ text: labels.missingFactors, style: 'notice' });
		if (result.effort) {
			const breakdown = effortBreakdown([result.effort]);
			content.push(heading(labels.effortBreakdown));
			content.push({ text: `${labels.productivity}: ${number(result.effort.productivity)}`, style: 'caption' });
			content.push(table([labels.activity, labels.hours, labels.share], ['*', 90, 90], breakdown.activities.map(activity => [
				{ text: activity.label, color: activity.color, bold: true },
				{ text: number(activity.hours), alignment: 'right' },
				{ text: percent.format(activity.percent / 100), alignment: 'right' },
			])));
		} else {
			const message = result.boundary.use_empirical_factors
				? (result.adjusted !== null ? labels.missingEmpiricals : labels.pending) : labels.disabled;
			content.push({ text: message, style: 'caption' });
		}
		content.push(heading(labels.functions));
		if (!result.functions.length) {
			content.push({ text: labels.noFunctions, style: 'caption' });
			continue;
		}
		content.push(table([labels.function, labels.type, 'DER', 'RLR / ALR', labels.complexity, labels.points, ...(countType === 'application' ? [] : [$localize`:@@countContribution:Counted FP`])],
			['*', 35, 30, 48, 56, 52, ...(countType === 'application' ? [] : [54])], result.functions.map(item => [
				{ stack: [
					{ text: item.function.name, bold: true },
					...(countType !== 'application' ? [{ text: countActionLabels[item.function.count_action ?? 'regular'], fontSize: 9, color: MUTED }] : []),
					...(item.function.previous_points != null ? [{ text: `${$localize`:@@previousFunctionPoints:Function points before change`}: ${item.function.previous_points}`, fontSize: 8, color: MUTED }] : []),
					...(item.function.description ? [{ text: item.function.description, color: MUTED, fontSize: 9 }] : []),
				] },
				item.function.type,
				{ text: number(item.derCount), alignment: 'right' },
				{ text: number(item.referenceCount), alignment: 'right' },
				item.complexity ? complexityLabels[item.complexity] : '—',
				{ text: number(item.points), alignment: 'right' },
				...(countType === 'application' ? [] : [{ text: number(countContribution(item, countType)), alignment: 'right' as const }]),
			])));
	}
	if (!data.measurements.length) content.push({ text: labels.noBoundaries, style: 'caption' });

	return {
		pageSize: 'A4',
		pageMargins: [40, 76, 40, 50],
		info: { title: `${title} - ${data.project.name}`, author: APP_AUTHOR, creator: APP_TITLE, creationDate: generated },
		images: { ...reportImages },
		header: {
			margin: [40, 20, 40, 0],
			stack: [
				{
					columns: [
						{ image: 'appLogo', width: 32 },
						{ text: APP_TITLE, color: INK, bold: true, fontSize: 15, margin: [0, 7, 0, 0] },
						{ text: title, alignment: 'right', fontSize: 10, color: MUTED, margin: [0, 10, 0, 0] },
					],
					columnGap: 8,
				},
				{ canvas: [{ type: 'line', x1: 0, y1: 5, x2: PAPER_WIDTH, y2: 5, lineWidth: 1.2, lineColor: BRAND_GOLD }], margin: [0, 7, 0, 0] },
			],
		},
		footer: (page, pages) => ({
			margin: [40, 6, 40, 0],
			stack: [
				{ canvas: [{ type: 'line', x1: 0, y1: 0, x2: PAPER_WIDTH, y2: 0, lineWidth: 0.7, lineColor: BRAND_GOLD }] },
				{
					table: {
						widths: [26, 120, '*'],
						body: [[
							{ image: 'companyLogo', width: 26 },
							{ image: 'companyName', width: 120, margin: [0, 7, 0, 0] },
							{ text: $localize`:@@pdfPageNumber:Page ${page}:page: of ${pages}:pages:`, alignment: 'right', color: INK, margin: [0, 8, 4, 0] },
						]],
					},
					layout: 'noBorders', fontSize: 9, margin: [0, 3, 0, 0],
				},
			],
		}),
		defaultStyle: { font: 'Roboto', fontSize: 10, color: INK },
		styles: {
			title: { fontSize: 23, bold: true, color: INK, margin: [0, 0, 0, 10] },
			identity: { fontSize: 12, bold: true, margin: [0, 0, 0, 4] },
			section: { fontSize: 13, bold: true, color: GOLD, margin: [0, 12, 0, 4] },
			tableHeader: { fontSize: 9, bold: true, color: INK, margin: [0, 4, 0, 4] },
			caption: { color: MUTED, fontSize: 9, margin: [0, 4, 0, 6] },
			notice: { color: GOLD, fontSize: 9, margin: [0, 3, 0, 8] },
		},
		content,
	};
}
