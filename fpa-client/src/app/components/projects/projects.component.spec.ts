import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting, TestRequest } from '@angular/common/http/testing';
import { ComponentFixture, TestBed } from '@angular/core/testing';
import { MatDialog, MatDialogRef } from '@angular/material/dialog';
import { MatSnackBar } from '@angular/material/snack-bar';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { provideRouter } from '@angular/router';
import { Subject } from 'rxjs';
import { environment } from '../../../environments/environment';
import { ProjectsComponent } from './projects.component';
import { ProjectFormDialogComponent } from './project-form-dialog/project-form-dialog.component';
import { ProjectDeleteDialogComponent } from './project-delete-dialog/project-delete-dialog.component';

const projects = [
	{ project: 'project-a', name: 'Inventory', description: 'Stock control', time: '2026-01-15T12:00:00Z', can_manage: true },
	{ project: 'project-b', name: 'Billing', description: null, time: '2026-02-20T12:00:00Z', can_manage: true },
];

describe('ProjectsComponent', () => {
	let fixture: ComponentFixture<ProjectsComponent>;
	let component: ProjectsComponent;
	let http: HttpTestingController;

	function request(page = 1, size = 10, name: string | null = null): TestRequest {
		const result = http.expectOne((req) => req.url === `${environment.apiBaseUrl}/projects`);
		expect(result.request.method).toBe('GET');
		expect(result.request.params.get('page')).toBe(String(page));
		expect(result.request.params.get('size')).toBe(String(size));
		expect(result.request.params.get('name')).toBe(name);
		return result;
	}

	function respond(req: TestRequest, index = 1, records = 100): void {
		const items = records ? projects : [];
		const pageSize = Number(req.request.params.get('size'));
		req.flush({ pages: Math.ceil(records / pageSize), index, size: items.length, records, items, can_manage: true });
		fixture.detectChanges();
	}

	beforeEach(async () => {
		await TestBed.configureTestingModule({
			imports: [ProjectsComponent],
			providers: [provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations(), provideRouter([])],
		}).compileComponents();
		http = TestBed.inject(HttpTestingController);
		fixture = TestBed.createComponent(ProjectsComponent);
		component = fixture.componentInstance;
		fixture.detectChanges();
	});

	afterEach(() => http.verify());

	it('loads the first page and renders API data', () => {
		expect(fixture.nativeElement.textContent).toContain('Loading projects');
		respond(request());
		const rows = fixture.nativeElement.querySelectorAll('tbody tr');
		expect(rows.length).toBe(2);
		expect(rows[0].textContent).toContain('Inventory');
		expect(rows[0].querySelector('a').getAttribute('href')).toBe('/projects/project-a/boundaries');
		expect(rows[0].textContent).toContain('Stock control');
		expect(rows[1].textContent).toContain('—');
		expect(rows[1].querySelector('a')).not.toBeNull();
		expect(rows[1].querySelector('.projects__delete')).not.toBeNull();
		expect(fixture.nativeElement.textContent).not.toContain('Manage users');
		expect(component.totalRecords()).toBe(100);
	});

	it('allows members to edit projects without offering creation or deletion', () => {
		request().flush({ pages: 1, index: 1, size: 1, records: 1, can_manage: false, items: [{ ...projects[0], can_manage: false }] });
		fixture.detectChanges();
		expect(fixture.nativeElement.querySelector('.projects__add')).toBeNull();
		expect(fixture.nativeElement.querySelector('.projects__delete')).toBeNull();
		expect(fixture.nativeElement.querySelector('[aria-label="Edit Inventory"]')).not.toBeNull();
	});

	it('uses the selected page and page size', () => {
		respond(request());
		component.changePage({ pageIndex: 2, pageSize: 25, length: 100 });
		respond(request(3, 25), 3);
		expect(component.pageIndex()).toBe(2);
		expect(component.pageSize()).toBe(25);
	});

	it('searches by name, resets pagination, and retains the filter on subsequent pages', () => {
		respond(request());
		component.changePage({ pageIndex: 2, pageSize: 10, length: 100 });
		respond(request(3), 3);

		const input: HTMLInputElement = fixture.nativeElement.querySelector('input');
		input.value = '  Inventory  ';
		input.dispatchEvent(new Event('input'));
		fixture.nativeElement.querySelector('form').dispatchEvent(new Event('submit', { cancelable: true }));
		respond(request(1, 10, 'Inventory'), 1, 15);
		expect(component.pageIndex()).toBe(0);
		component.changePage({ pageIndex: 1, pageSize: 10, length: 15 });
		respond(request(2, 10, 'Inventory'), 2, 15);
		component.clearSearch();
		respond(request());
		expect(component.filter()).toBe('');
	});

	it('cancels the previous request when a new search is submitted', () => {
		const initial = request();
		component.searchTerm.set('Billing');
		component.search();
		expect(initial.cancelled).toBeTrue();
		respond(request(1, 10, 'Billing'));
		expect(component.loading()).toBeFalse();
	});

	it('retries the requested page after an error', () => {
		respond(request());
		component.changePage({ pageIndex: 3, pageSize: 10, length: 100 });
		request(4).flush('Unavailable', { status: 503, statusText: 'Service Unavailable' });
		fixture.detectChanges();
		expect(fixture.nativeElement.querySelector('[role="alert"]').textContent).toContain('Could not load projects');
		fixture.nativeElement.querySelector('[role="alert"] button').click();
		respond(request(4), 4);
		expect(component.error()).toBeFalse();
		expect(component.pageIndex()).toBe(3);
	});

	it('distinguishes an empty project list from an empty search result', () => {
		respond(request(), 1, 0);
		expect(fixture.nativeElement.textContent).toContain('No projects yet.');
		component.searchTerm.set('Missing');
		component.search();
		respond(request(1, 10, 'Missing'), 1, 0);
		expect(fixture.nativeElement.textContent).toContain('No projects match your search.');
	});

	it('returns to the last valid page when the result set shrinks', () => {
		respond(request());
		component.changePage({ pageIndex: 9, pageSize: 10, length: 100 });
		request(10).flush({ pages: 2, index: 10, size: 0, records: 15, items: [] });
		respond(request(2), 2, 15);
		expect(component.pageIndex()).toBe(1);
	});

	it('opens the create form and refreshes the list after a successful save', () => {
		respond(request());
		const closed = new Subject<boolean>();
		const open = spyOn(fixture.debugElement.injector.get(MatDialog), 'open').and.returnValue({
			afterClosed: () => closed.asObservable(),
		} as MatDialogRef<unknown, boolean>);
		const notice = spyOn(fixture.debugElement.injector.get(MatSnackBar), 'open');
		fixture.nativeElement.querySelector('.projects__add').click();
		expect(open).toHaveBeenCalledWith(ProjectFormDialogComponent, jasmine.objectContaining({ data: null }));
		closed.next(true);
		respond(request(), 1, 101);
		expect(notice).toHaveBeenCalled();
		expect(component.totalRecords()).toBe(101);
	});

	it('opens edit for the selected project and preserves search and pagination after success', () => {
		respond(request());
		component.searchTerm.set('Inventory');
		component.search();
		respond(request(1, 10, 'Inventory'), 1, 15);
		component.changePage({ pageIndex: 1, pageSize: 10, length: 15 });
		respond(request(2, 10, 'Inventory'), 2, 15);
		const closed = new Subject<boolean>();
		const open = spyOn(fixture.debugElement.injector.get(MatDialog), 'open').and.returnValue({
			afterClosed: () => closed.asObservable(),
		} as MatDialogRef<unknown, boolean>);
		spyOn(fixture.debugElement.injector.get(MatSnackBar), 'open');
		fixture.nativeElement.querySelector('[aria-label="Edit Inventory"]').click();
		expect(open).toHaveBeenCalledWith(ProjectFormDialogComponent, jasmine.objectContaining({ data: projects[0] }));
		closed.next(true);
		respond(request(2, 10, 'Inventory'), 2, 15);
		expect(component.pageIndex()).toBe(1);
	});

	it('does not refresh after cancelling deletion and corrects pagination after deleting', () => {
		respond(request());
		component.changePage({ pageIndex: 9, pageSize: 10, length: 100 });
		respond(request(10), 10);
		const closed = new Subject<boolean>();
		const open = spyOn(fixture.debugElement.injector.get(MatDialog), 'open').and.returnValue({
			afterClosed: () => closed.asObservable(),
		} as MatDialogRef<unknown, boolean>);
		spyOn(fixture.debugElement.injector.get(MatSnackBar), 'open');
		fixture.nativeElement.querySelector('[aria-label="Delete Inventory"]').click();
		expect(open).toHaveBeenCalledWith(ProjectDeleteDialogComponent, jasmine.objectContaining({ data: projects[0] }));
		closed.next(false);
		closed.complete();
		http.expectNone((req) => req.url === `${environment.apiBaseUrl}/projects`);

		const confirmed = new Subject<boolean>();
		open.and.returnValue({ afterClosed: () => confirmed.asObservable() } as MatDialogRef<unknown, boolean>);
		fixture.nativeElement.querySelector('[aria-label="Delete Inventory"]').click();
		confirmed.next(true);
		request(10).flush({ pages: 9, index: 10, size: 0, records: 90, items: [] });
		respond(request(9), 9, 90);
		expect(component.pageIndex()).toBe(8);
	});
});
