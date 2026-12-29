import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { MatDialog, MatDialogRef } from '@angular/material/dialog';
import { MatSnackBar } from '@angular/material/snack-bar';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { provideRouter } from '@angular/router';
import { RouterTestingHarness } from '@angular/router/testing';
import { Subject } from 'rxjs';
import { environment } from '../../../environments/environment';
import { FunctionsComponent } from './functions.component';
import { FunctionDeleteDialogComponent } from './function-delete-dialog/function-delete-dialog.component';

const url = `${environment.apiBaseUrl}/projects/project-a`;
const project = { project: 'project-a', name: 'Inventory', description: null, time: '2026-01-15T12:00:00Z', can_manage: false };
const body = { id: 'data-a', name: 'Stock', description: null, rlrs: [] };

describe('FunctionsComponent', () => {
	let harness: RouterTestingHarness;
	let component: FunctionsComponent;
	let http: HttpTestingController;

	async function open(boundaryId = 'boundary-a') {
		component = await harness.navigateByUrl(`/projects/project-a/boundaries/${boundaryId}/functions`, FunctionsComponent);
	}

	function context(boundaryId = 'boundary-a') {
		http.expectOne(url).flush(project);
		http.expectOne(`${url}/frontiers/${boundaryId}`).flush({ frontier: boundaryId, name: 'Warehouse', description: null });
		http.expectOne(`${url}/frontiers/${boundaryId}/counts`).flush([{ count_id: boundaryId + '-count', frontier: boundaryId, name: 'Initial', stage: 'Release 1', count_type: 'application', created_at: '2026-01-01T00:00:00Z', closed_at: null }]);
	}

	function page(boundaryId = 'boundary-a', index = 1, records = 1, type: string | null = null, name: string | null = null) {
		const request = http.expectOne(req => req.url === `${url}/frontiers/${boundaryId}/functions`);
		expect(request.request.params.get('page')).toBe(String(index));
		expect(request.request.params.get('count')).toBe(boundaryId + '-count');
		expect(request.request.params.get('type')).toBe(type);
		expect(request.request.params.get('name')).toBe(name);
		request.flush({ pages: Math.ceil(records / 10), index, size: records ? 1 : 0, records, items: records ? [{ ALI: body }] : [] });
		harness.detectChanges();
	}

	beforeEach(async () => {
		await TestBed.configureTestingModule({
			imports: [FunctionsComponent],
			providers: [provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations(),
				provideRouter([{ path: 'projects/:projectId/boundaries/:boundaryId/functions', component: FunctionsComponent }])],
		}).compileComponents();
		http = TestBed.inject(HttpTestingController);
		harness = await RouterTestingHarness.create();
	});

	afterEach(() => http.verify());

	it('verifies both parent resources before loading functions', async () => {
		await open();
		http.expectNone(`${url}/frontiers/boundary-a/functions`);
		context(); page();
		expect(harness.routeNativeElement?.textContent).toContain('Inventory');
		expect(harness.routeNativeElement?.textContent).toContain('Warehouse');
		expect(harness.routeNativeElement?.textContent).toContain('Stock');
		expect(harness.routeNativeElement?.textContent).toContain('Edit count');
		expect(harness.routeNativeElement?.textContent).not.toContain('New count');
		expect(harness.routeNativeElement?.textContent).not.toContain('Finalize count');
		component.project.set({ ...project, can_manage: true });
		harness.detectChanges();
		expect(harness.routeNativeElement?.textContent).toContain('New count');
		expect(harness.routeNativeElement?.textContent).toContain('Finalize count');
	});

	it('restarts the scoped list when changing boundaries and cancels the old request', async () => {
		await open(); context();
		const old = http.expectOne(req => req.url === `${url}/frontiers/boundary-a/functions`);
		await open('boundary-b');
		expect(old.cancelled).toBeTrue();
		context('boundary-b'); page('boundary-b', 1, 0);
		expect(component.boundary()?.frontier).toBe('boundary-b');
		expect(component.functions()).toEqual([]);
	});

	it('filters name and type and resets the filters', async () => {
		await open(); context(); page();
		component.searchTerm.set(' Stock ');
		component.selectedType.set('ALI');
		component.search(); page('boundary-a', 1, 1, 'ALI', 'Stock');
		component.clearSearch(); page();
		expect(component.filter()).toBe('');
		expect(component.typeFilter()).toBe('');
	});

	it('passes the selected project and boundary to deletion and refreshes after success', async () => {
		await open(); context(); page();
		const closed = new Subject<boolean>();
		const injector = harness.routeDebugElement!.injector;
		const dialog = spyOn(injector.get(MatDialog), 'open').and.returnValue({ afterClosed: () => closed.asObservable() } as MatDialogRef<unknown, boolean>);
		spyOn(injector.get(MatSnackBar), 'open');
		const record = component.functions()[0];
		component.confirmDelete(record);
		expect(dialog).toHaveBeenCalledWith(FunctionDeleteDialogComponent, jasmine.objectContaining({ data: { projectId: 'project-a', boundaryId: 'boundary-a', record, countId: 'boundary-a-count', baselineRemoval: false } }));
		closed.next(true);
		page('boundary-a', 1, 0);
		expect(component.totalRecords()).toBe(0);
		closed.complete();
	});
	it('loads a selected historical count without mixing functions and exposes it as read-only', async () => {
		await open();
		http.expectOne(url).flush(project);
		http.expectOne(`${url}/frontiers/boundary-a`).flush({ frontier: 'boundary-a', name: 'Warehouse', description: null });
		const active = { count_id: 'boundary-a-count', frontier: 'boundary-a', name: 'Current', stage: 'Release 2', count_type: 'enhancement', created_at: '2026-02-01T00:00:00Z', closed_at: null };
		const history = { ...active, count_id: 'older', name: 'Historical', stage: 'Release 1', count_type: 'application', closed_at: '2026-01-02T00:00:00Z' };
		http.expectOne(`${url}/frontiers/boundary-a/counts`).flush([active, history]);
		page();
		component.selectCount('older');
		const request = http.expectOne(req => req.url === `${url}/frontiers/boundary-a/functions` && req.params.get('count') === 'older');
		request.flush({ pages: 1, index: 1, size: 1, records: 1, items: [{ ALI: { ...body, name: 'Old file' } }] });
		expect(component.countClosed()).toBeTrue();
		expect(component.functions()[0].name).toBe('Old file');
		expect(component.countType()).toBe('application');
	});

});
