import { measureBoundary } from '../../../services/function-points';
import { DataFunction } from '../../../services/functions.service';
import { buildCalculationReport, CalculationReportData, reportFilename } from './calculation-report';

const project = { project: 'p', name: 'Project / Test', description: 'Project description', time: '2026-01-01T00:00:00Z' };
const boundary = { frontier: 'b', name: 'First boundary', description: null, use_empirical_factors: true };
const file: DataFunction = {
	id: 'f', type: 'ALI', name: 'Customer', description: 'Customer details',
	rlrs: [{ name: 'Record', description: null, ders: [{ name: 'ID', description: null }] }],
};
const empirical = [
	{ empirical: 'Productivity' as const, value: 10 }, { empirical: 'Planning' as const, value: 15 },
	{ empirical: 'Coordination' as const, value: 20 }, { empirical: 'Testing' as const, value: 20 },
	{ empirical: 'Deployment' as const, value: 10 },
];
const first = measureBoundary(boundary, [file], [], empirical);
const second = measureBoundary({ ...boundary, frontier: 'c', name: 'Second boundary', use_empirical_factors: false }, [file], [], []);
const report: CalculationReportData = { project, measurements: [first, second] };
const reportImages = { appLogo: 'app-logo-data', companyLogo: 'logo-data', companyName: 'name-data' };

describe('Calculation PDF report', () => {
	it('includes the application identity, author images and repeated page numbering', () => {
		const definition = buildCalculationReport(report, 'en', reportImages, new Date('2026-01-10T00:00:00Z'));
		expect(definition.pageSize).toBe('A4');
		expect(definition.info?.author).toBe('Code Solver');
		expect(definition.images).toEqual(reportImages);
		expect(JSON.stringify(definition.header)).toContain('FPA Calculator');
		expect(JSON.stringify(definition.header)).toContain('"image":"appLogo"');
		expect(typeof definition.footer).toBe('function');
		if (typeof definition.footer === 'function') {
			const content = JSON.stringify(definition.footer(2, 4, { width: 595, height: 842, orientation: 'portrait' }));
			expect(content).toContain('"image":"companyLogo"');
			expect(content).toContain('"image":"companyName"');
			expect(content).toContain('Page 2 of 4');
		}
	});

	it('uses project-wide totals, graph values, boundary sections and repeating table headers', () => {
		const definition = buildCalculationReport(report, 'pt', reportImages);
		const content = JSON.stringify(definition.content);
		expect(content).toContain('Project report');
		expect(content).toContain('First boundary');
		expect(content).toContain('Second boundary');
		expect(content).toContain('115,5');
		expect(content).toContain('Customer details');
		expect(content).toContain('"headerRows":1');
		expect(content).toContain('"pageBreak":"before"');
		expect(content).toContain('stroke-dasharray');
		expect(content).toContain('Effort disabled');
	});

	it('produces a boundary-scoped report and a file-system-safe localized filename', () => {
		const scope = { project, boundary, measurements: [first] };
		const definition = buildCalculationReport(scope, 'en', reportImages);
		const content = JSON.stringify(definition.content);
		expect(definition.images).toEqual(reportImages);
		expect(JSON.stringify(definition.header)).toContain('"image":"appLogo"');
		expect(content).toContain('Boundary report');
		expect(content).toContain('First boundary');
		expect(content).not.toContain('Second boundary');
		expect(content).not.toContain('"pageBreak":"before"');
		expect(reportFilename(scope)).toBe('boundary-report - Project - Test - First boundary.pdf');
		expect(reportFilename(report)).toBe('project-report - Project - Test.pdf');
	});

	it('preserves incomplete and unavailable results rather than reporting zero hours', () => {
		const pending = measureBoundary(boundary, [{ id: 't', type: 'EE', name: 'Incomplete', description: null, alrs: [] }], [], empirical);
		const content = JSON.stringify(buildCalculationReport({ project, measurements: [pending] }, 'en', reportImages).content);
		expect(content).toContain('1 functions need DER or RLR information');
		expect(content).toContain('Pending estimate');
		expect(content).toContain('No effort estimate is available');
		expect(content).toContain('—');
	});
});
