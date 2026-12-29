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
import { BoundariesComponent } from './boundaries.component';
import { BoundaryFormDialogComponent } from './boundary-form-dialog/boundary-form-dialog.component';
import { BoundaryDeleteDialogComponent } from './boundary-delete-dialog/boundary-delete-dialog.component';

const url = `${environment.apiBaseUrl}/projects`;
const project = { project: 'project-a', name: 'Inventory', description: null, time: '2026-01-15T12:00:00Z', can_manage: true };
const boundary = { frontier: 'boundary-a', name: 'Warehouse', description: 'Storage' };

describe('BoundariesComponent', () => {
	let harness: RouterTestingHarness;
	let component: BoundariesComponent;
	let http: HttpTestingController;

	async function open(projectId = project.project) {
		component = await harness.navigateByUrl(`/projects/${projectId}/boundaries`, BoundariesComponent);
	}

	function loadProject(projectId = project.project) {
		http.expectOne(`${url}/${projectId}`).flush({ ...project, project: projectId });
	}

	function page(projectId = project.project, index = 1, records = 10, name: string | null = null) {
		const request = http.expectOne(req => req.url === `${url}/${projectId}/frontiers`);
		expect(request.request.params.get('page')).toBe(String(index));
		expect(request.request.params.get('size')).toBe('10');
		expect(request.request.params.get('name')).toBe(name);
		request.flush({ pages: Math.ceil(records / 10), index, size: records ? 1 : 0, records, items: records ? [boundary] : [] });
		harness.detectChanges();
	}

	beforeEach(async () => {
		await TestBed.configureTestingModule({
			imports: [BoundariesComponent],
			providers: [provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations(),
				provideRouter([{ path: 'projects/:projectId/boundaries', component: BoundariesComponent }])],
		}).compileComponents();
		http = TestBed.inject(HttpTestingController);
		harness = await RouterTestingHarness.create();
	});

	afterEach(() => http.verify());

	it('loads and displays the project from the URL before requesting its boundaries', async () => {
		await open();
		http.expectNone(`${url}/${project.project}/frontiers`);
		loadProject();
		page();
		expect(harness.routeNativeElement?.textContent).toContain('Inventory');
		expect(harness.routeNativeElement?.textContent).toContain('Warehouse');
	});

	it('allows members to edit boundaries without offering creation or deletion', async () => {
		await open();
		http.expectOne(`${url}/${project.project}`).flush({ ...project, can_manage: false });
		page();
		expect(harness.routeNativeElement?.querySelector('.boundaries__add')).toBeNull();
		expect(harness.routeNativeElement?.querySelector('.boundaries__delete')).toBeNull();
		expect(harness.routeNativeElement?.querySelector('[aria-label="Edit Warehouse"]')).not.toBeNull();
	});

	it('does not list or offer to create boundaries for a missing project', async () => {
		await open('missing');
		http.expectOne(`${url}/missing`).flush({}, { status: 404, statusText: 'Not Found' });
		harness.detectChanges();
		http.expectNone(`${url}/missing/frontiers`);
		expect(harness.routeNativeElement?.querySelector('.boundaries__add')).toBeNull();
		expect(harness.routeNativeElement?.textContent).toContain('This project no longer exists.');
	});

	it('cancels requests and resets the list when navigating to a different project', async () => {
		await open();
		loadProject();
		const previous = http.expectOne(req => req.url === `${url}/${project.project}/frontiers`);
		await open('project-b');
		expect(previous.cancelled).toBeTrue();
		loadProject('project-b');
		page('project-b', 1, 0);
		expect(component.project()?.project).toBe('project-b');
		expect(component.boundaries()).toEqual([]);
	});

	it('filters boundaries and keeps the project ID for updates to the list', async () => {
		await open(); loadProject(); page();
		component.searchTerm.set('  Warehouse  ');
		component.search();
		page(project.project, 1, 11, 'Warehouse');
		component.changePage({ pageIndex: 1, pageSize: 10, length: 11 });
		page(project.project, 2, 11, 'Warehouse');
		expect(component.pageIndex()).toBe(1);
		component.clearSearch();
		page();
		expect(component.filter()).toBe('');
	});

	it('opens forms and refreshes the selected project only after a saved boundary', async () => {
		await open(); loadProject(); page();
		const closed = new Subject<boolean>();
		const injector = harness.routeDebugElement!.injector;
		const spy = spyOn(injector.get(MatDialog), 'open').and.returnValue({ afterClosed: () => closed.asObservable() } as MatDialogRef<unknown, boolean>);
		spyOn(injector.get(MatSnackBar), 'open');
		component.openBoundaryForm(boundary);
		expect(spy).toHaveBeenCalledWith(BoundaryFormDialogComponent, jasmine.objectContaining({ data: { projectId: project.project, boundary } }));
		closed.next(true);
		page();
		closed.complete();
	});

	it('confirms deletion of a scoped boundary and returns to the last valid page', async () => {
		await open(); loadProject(); page(project.project, 1, 11);
		component.changePage({ pageIndex: 1, pageSize: 10, length: 11 });
		page(project.project, 2, 11);
		const closed = new Subject<boolean>();
		const injector = harness.routeDebugElement!.injector;
		const spy = spyOn(injector.get(MatDialog), 'open').and.returnValue({ afterClosed: () => closed.asObservable() } as MatDialogRef<unknown, boolean>);
		spyOn(injector.get(MatSnackBar), 'open');
		component.confirmDelete(boundary);
		expect(spy).toHaveBeenCalledWith(BoundaryDeleteDialogComponent, jasmine.objectContaining({ data: { projectId: project.project, boundary } }));
		closed.next(true);
		http.expectOne(req => req.url === `${url}/${project.project}/frontiers` && req.params.get('page') === '2').flush({ pages: 1, index: 2, size: 0, records: 10, items: [] });
		page();
		expect(component.pageIndex()).toBe(0);
		closed.complete();
	});
});
