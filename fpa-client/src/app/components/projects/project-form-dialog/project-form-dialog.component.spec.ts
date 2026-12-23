import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { MAT_DIALOG_DATA, MatDialogRef } from '@angular/material/dialog';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { environment } from '../../../../environments/environment';
import { Project } from '../../../services/projects.service';
import { ProjectFormDialogComponent } from './project-form-dialog.component';

const url = `${environment.apiBaseUrl}/projects`;
const project: Project = { project: 'project-a', name: 'Inventory', description: 'Stock control', time: '2026-01-15T12:00:00Z' };

describe('ProjectFormDialogComponent', () => {
	let http: HttpTestingController;
	let dialog: { close: jasmine.Spy; disableClose: boolean };

	function setup(data: Project | null) {
		TestBed.overrideProvider(MAT_DIALOG_DATA, { useValue: data });
		const fixture = TestBed.createComponent(ProjectFormDialogComponent);
		fixture.detectChanges();
		return fixture;
	}

	beforeEach(async () => {
		dialog = { close: jasmine.createSpy('close'), disableClose: false };
		await TestBed.configureTestingModule({
			imports: [ProjectFormDialogComponent],
			providers: [
				provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations(),
				{ provide: MAT_DIALOG_DATA, useValue: null },
				{ provide: MatDialogRef, useValue: dialog },
			],
		}).compileComponents();
	});

	afterEach(() => TestBed.inject(HttpTestingController).verify());

	it('rejects blank and oversized names without sending requests', () => {
		const component = setup(null).componentInstance;
		http = TestBed.inject(HttpTestingController);
		component.form.controls.name.setValue('   ');
		component.save();
		expect(component.form.invalid).toBeTrue();
		component.form.controls.name.setValue('x'.repeat(256));
		component.save();
		expect(component.form.invalid).toBeTrue();
		http.expectNone(url);
	});

	it('creates a project, prevents duplicate submission and closes after success', () => {
		const component = setup(null).componentInstance;
		http = TestBed.inject(HttpTestingController);
		component.form.setValue({ name: '  New project  ', description: '  ', count_type: 'application' });
		component.save();
		component.save();
		const req = http.expectOne(url);
		expect(req.request.method).toBe('POST');
		expect(req.request.body).toEqual({ name: 'New project', description: null, count_type: 'application' });
		expect(component.saving()).toBeTrue();
		expect(dialog.disableClose).toBeTrue();
		req.flush({ ...project, name: 'New project', description: null }, { status: 201, statusText: 'Created' });
		expect(dialog.close).toHaveBeenCalledOnceWith(true);
	});

	it('pre-fills the edit form and updates the selected project', () => {
		const component = setup(project).componentInstance;
		http = TestBed.inject(HttpTestingController);
		expect(component.form.getRawValue()).toEqual({ name: 'Inventory', description: 'Stock control', count_type: 'application' });
		component.form.controls.name.setValue('Updated inventory');
		component.save();
		const req = http.expectOne(`${url}/${project.project}`);
		expect(req.request.method).toBe('PUT');
		expect(req.request.body).toEqual({ name: 'Updated inventory', description: 'Stock control', count_type: 'application' });
		req.flush({ ...project, name: 'Updated inventory' });
		expect(dialog.close).toHaveBeenCalledOnceWith(true);
	});

	it('keeps the form open with its inputs on duplicate names and permits retry', () => {
		const component = setup(null).componentInstance;
		http = TestBed.inject(HttpTestingController);
		component.form.setValue({ name: 'Inventory', description: 'Description', count_type: 'application' });
		component.save();
		http.expectOne(url).flush({}, { status: 409, statusText: 'Conflict' });
		expect(component.error()).toContain('already exists');
		expect(component.saving()).toBeFalse();
		expect(dialog.disableClose).toBeFalse();
		expect(dialog.close).not.toHaveBeenCalled();
		expect(component.form.getRawValue()).toEqual({ name: 'Inventory', description: 'Description', count_type: 'application' });
		component.form.controls.name.setValue('Unique');
		component.save();
		http.expectOne(url).flush({ ...project, name: 'Unique' });
		expect(dialog.close).toHaveBeenCalledOnceWith(true);
	});
});
