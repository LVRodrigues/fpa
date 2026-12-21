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
const project = { project: 'project-a', name: 'Inventory', description: null, time: '2026-01-15T12:00:00Z' };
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
	}

	function page(boundaryId = 'boundary-a', index = 1, records = 1, type: string | null = null, name: string | null = null) {
		const request = http.expectOne(req => req.url === `${url}/frontiers/${boundaryId}/functions`);
		expect(request.request.params.get('page')).toBe(String(index));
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
		expect(dialog).toHaveBeenCalledWith(FunctionDeleteDialogComponent, jasmine.objectContaining({ data: { projectId: 'project-a', boundaryId: 'boundary-a', record } }));
		closed.next(true);
		page('boundary-a', 1, 0);
		expect(component.totalRecords()).toBe(0);
		closed.complete();
	});
});
