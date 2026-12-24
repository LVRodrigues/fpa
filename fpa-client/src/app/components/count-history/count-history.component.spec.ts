import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { provideRouter } from '@angular/router';
import { RouterTestingHarness } from '@angular/router/testing';
import { environment } from '../../../environments/environment';
import { CountHistoryComponent } from './count-history.component';

describe('CountHistoryComponent', () => {
	it('requests only the selected boundary history and displays measurement and application variation separately', async () => {
		await TestBed.configureTestingModule({
			imports: [CountHistoryComponent],
			providers: [provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations(),
				provideRouter([{ path: 'projects/:projectId/boundaries/:boundaryId/history', component: CountHistoryComponent }])],
		}).compileComponents();
		const http = TestBed.inject(HttpTestingController);
		const harness = await RouterTestingHarness.create();
		const component = await harness.navigateByUrl('/projects/p/boundaries/b/history', CountHistoryComponent);
		const url = `${environment.apiBaseUrl}/projects/p`;
		const count = (id: string, type: string, size: number, after: number, before: number | null, source?: string) => ({
			count_id: id, frontier: 'b', name: id, count_type: type, stage: '',
			created_at: '2026-01-01T00:00:00Z', closed_at: '2026-01-01T00:00:00Z', source_count: source,
			result: { unadjusted: size, breakdown: { baselineAfter: after, baselineBefore: before, added: 0, changed: 3, deleted: 9, conversion: 0 } },
		});
		http.expectOne(url).flush({ project: 'p', name: 'Project' });
		http.expectOne(url + '/frontiers/b').flush({ frontier: 'b', name: 'Boundary' });
		http.expectOne(url + '/frontiers/b/counts').flush([
			count('initial', 'application', 22, 22, null),
			count('enhancement', 'enhancement', 12, 13, 22, 'initial'),
			{ ...count('updated', 'application', 13, 13, null, 'enhancement'), generated_application: true },
		]);
		harness.detectChanges();
		expect(component.latestBaseline()?.applicationPoints).toBe(13);
		expect(component.latestEnhancement()?.measuredPoints).toBe(12);
		expect(component.latestEnhancement()?.variation).toBe(-9);
		component.select(component.layout().points.find(point => point.count.count_id === 'enhancement')!);
		harness.detectChanges();
		expect(harness.routeNativeElement?.querySelector('.selection')?.textContent).toContain('12');
		expect(harness.routeNativeElement?.querySelectorAll('.history-point').length).toBe(3);
		expect(harness.routeNativeElement?.querySelectorAll('.edge').length).toBe(2);
		expect(harness.routeNativeElement?.querySelector('.selection a')?.getAttribute('href')).toContain('count=enhancement');
		http.verify();
	});
});
