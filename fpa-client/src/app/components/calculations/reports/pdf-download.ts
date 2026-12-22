import pdfMake from 'pdfmake/build/pdfmake';
import pdfFonts from 'pdfmake/build/vfs_fonts';
import { buildCalculationReport, CalculationReportData, reportFilename } from './calculation-report';

pdfMake.addVirtualFileSystem(pdfFonts);

export async function downloadCalculationReport(data: CalculationReportData, locale: string): Promise<void> {
	await pdfMake.createPdf(buildCalculationReport(data, locale)).download(reportFilename(data));
}
