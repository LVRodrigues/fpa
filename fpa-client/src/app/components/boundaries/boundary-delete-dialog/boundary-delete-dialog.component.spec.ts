import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { MAT_DIALOG_DATA, MatDialogRef } from '@angular/material/dialog';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { environment } from '../../../../environments/environment';
import { Boundary } from '../../../services/boundaries.service';
import { BoundaryDeleteDialogComponent } from './boundary-delete-dialog.component';

const projectId = 'project-a';
const boundary: Boundary = { frontier: 'boundary-a', name: 'Warehouse', description: null };
const url = `${environment.apiBaseUrl}/projects/${projectId}/frontiers/${boundary.frontier}`;

describe('BoundaryDeleteDialogComponent', () => {
	let component: BoundaryDeleteDialogComponent;
	let http: HttpTestingController;
	let dialog: { close: jasmine.Spy; disableClose: boolean };

	beforeEach(async () => {
		dialog = { close: jasmine.createSpy('close'), disableClose: false };
		await TestBed.configureTestingModule({
			imports: [BoundaryDeleteDialogComponent],
			providers: [provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations(),
				{ provide: MAT_DIALOG_DATA, useValue: { projectId, boundary } },
				{ provide: MatDialogRef, useValue: dialog }],
		}).compileComponents();
		const fixture = TestBed.createComponent(BoundaryDeleteDialogComponent);
		component = fixture.componentInstance;
		http = TestBed.inject(HttpTestingController);
		fixture.detectChanges();
	});

	afterEach(() => http.verify());

	it('deletes only after confirmation on the scoped endpoint', () => {
		http.expectNone(url);
		component.remove();
		component.remove();
		const request = http.expectOne(url);
		expect(request.request.method).toBe('DELETE');
		request.flush(null, { status: 204, statusText: 'No Content' });
		expect(dialog.close).toHaveBeenCalledOnceWith(true);
	});

	it('explains related-record constraints and permits cancellation', () => {
		component.remove();
		http.expectOne(url).flush({}, { status: 412, statusText: 'Precondition Failed' });
		expect(component.error()).toContain('related records');
		expect(component.deleting()).toBeFalse();
		expect(dialog.disableClose).toBeFalse();
		expect(dialog.close).not.toHaveBeenCalled();
	});
});
