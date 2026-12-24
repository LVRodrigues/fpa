import pdfMake from 'pdfmake/build/pdfmake';
import pdfFonts from 'pdfmake/build/vfs_fonts';
import { buildCalculationReport, CalculationReportData, reportFilename } from './calculation-report';

pdfMake.addVirtualFileSystem(pdfFonts);

async function loadReportImage(filename: string): Promise<string> {
	const image = new Image();
	image.src = new URL(filename, document.baseURI).href;
	await image.decode();

	const canvas = document.createElement('canvas');
	canvas.width = image.naturalWidth;
	canvas.height = image.naturalHeight;
	const context = canvas.getContext('2d');
	if (!context) throw new Error('Could not render the report image.');
	context.drawImage(image, 0, 0);
	return canvas.toDataURL('image/png');
}

export async function downloadCalculationReport(data: CalculationReportData, locale: string): Promise<void> {
	const [appLogo, companyLogo, companyName] = await Promise.all([
		loadReportImage('app-logo.png'),
		loadReportImage('codesolver-logo-black.svg'),
		loadReportImage('codesolver-name-black.svg'),
	]);
	await pdfMake.createPdf(buildCalculationReport(data, locale, { appLogo, companyLogo, companyName })).download(reportFilename(data));
}
