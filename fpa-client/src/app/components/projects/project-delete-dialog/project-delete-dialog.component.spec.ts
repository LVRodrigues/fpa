import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { ComponentFixture, TestBed } from '@angular/core/testing';
import { MAT_DIALOG_DATA, MatDialogRef } from '@angular/material/dialog';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { environment } from '../../../../environments/environment';
import { Project } from '../../../services/projects.service';
import { ProjectDeleteDialogComponent } from './project-delete-dialog.component';

const project: Project = { project: 'project-a', name: 'Inventory', description: null, time: '2026-01-15T12:00:00Z' };
const url = `${environment.apiBaseUrl}/projects/${project.project}`;

describe('ProjectDeleteDialogComponent', () => {
	let fixture: ComponentFixture<ProjectDeleteDialogComponent>;
	let component: ProjectDeleteDialogComponent;
	let http: HttpTestingController;
	let dialog: { close: jasmine.Spy; disableClose: boolean };

	beforeEach(async () => {
		dialog = { close: jasmine.createSpy('close'), disableClose: false };
		await TestBed.configureTestingModule({
			imports: [ProjectDeleteDialogComponent],
			providers: [
				provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations(),
				{ provide: MAT_DIALOG_DATA, useValue: project },
				{ provide: MatDialogRef, useValue: dialog },
			],
		}).compileComponents();
		fixture = TestBed.createComponent(ProjectDeleteDialogComponent);
		component = fixture.componentInstance;
		http = TestBed.inject(HttpTestingController);
		fixture.detectChanges();
	});

	afterEach(() => http.verify());

	it('identifies the project and only deletes after confirmation', () => {
		expect(fixture.nativeElement.textContent).toContain(project.name);
		http.expectNone(url);
		component.remove();
		component.remove();
		const req = http.expectOne(url);
		expect(req.request.method).toBe('DELETE');
		expect(dialog.disableClose).toBeTrue();
		req.flush(null, { status: 204, statusText: 'No Content' });
		expect(dialog.close).toHaveBeenCalledOnceWith(true);
	});

	it('explains related-record constraints and does not close on failure', () => {
		component.remove();
		http.expectOne(url).flush({}, { status: 412, statusText: 'Precondition Failed' });
		fixture.detectChanges();
		expect(fixture.nativeElement.querySelector('[role="alert"]').textContent).toContain('related records');
		expect(component.deleting()).toBeFalse();
		expect(dialog.disableClose).toBeFalse();
		expect(dialog.close).not.toHaveBeenCalled();
	});
});
