import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { provideRouter } from '@angular/router';
import { RouterTestingHarness } from '@angular/router/testing';
import { environment } from '../../../environments/environment';
import { ProjectGraphComponent } from './project-graph.component';

describe('ProjectGraphComponent', () => {
	it('selects the boundary from the route after loading the asynchronous options and highlights relations', async () => {
		await TestBed.configureTestingModule({
			imports: [ProjectGraphComponent],
			providers: [provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations(),
				provideRouter([{ path: 'projects/:projectId/graph', component: ProjectGraphComponent }])],
		}).compileComponents();
		const http = TestBed.inject(HttpTestingController);
		const harness = await RouterTestingHarness.create();
		const component = await harness.navigateByUrl('/projects/p/graph?boundary=b', ProjectGraphComponent);
		const url = `${environment.apiBaseUrl}/projects/p`;
		http.expectOne(url).flush({ project: 'p', name: 'Project', description: null, time: '' });
		http.expectOne(req => req.url === url + '/frontiers').flush({ index: 1, pages: 1, items: [
			{ frontier: 'a', name: 'First', description: null }, { frontier: 'b', name: 'Second', description: null },
		] });
		const count = (frontier: string) => ({ count_id: frontier + '-count', frontier, name: 'Initial', stage: 'Stage', count_type: 'application', created_at: '2026-01-01T00:00:00Z', closed_at: null });
		http.expectOne(url + '/frontiers/a/counts').flush([count('a')]);
		http.expectOne(url + '/frontiers/b/counts').flush([count('b')]);
		const file = { id: 'file', name: 'File', description: null, rlrs: [] };
		http.expectOne(req => req.url === url + '/frontiers/a/functions').flush({ index: 1, pages: 1, items: [{ ALI: file }] });
		http.expectOne(req => req.url === url + '/frontiers/b/functions').flush({ index: 1, pages: 1, items: [
			{ EE: { id: 'entry', name: 'Entry', description: null, alrs: [{ ALI: file }] } },
		] });
		harness.detectChanges();
		const select = harness.routeNativeElement!.querySelector('select') as HTMLSelectElement;
		expect(select.value).toBe('b');
		expect(component.layout().edges.length).toBe(1);
		component.selectNode('entry');
		harness.detectChanges();
		expect(harness.routeNativeElement!.querySelectorAll('.reference.highlighted').length).toBe(1);
		expect(harness.routeNativeElement!.querySelector('.details')?.textContent).toContain('File');
		http.verify();
	});
});
