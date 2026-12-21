import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { MAT_DIALOG_DATA, MatDialogRef } from '@angular/material/dialog';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { environment } from '../../../../environments/environment';
import { Boundary } from '../../../services/boundaries.service';
import { BoundaryFormDialogComponent } from './boundary-form-dialog.component';

const projectId = 'project-a';
const url = `${environment.apiBaseUrl}/projects/${projectId}/frontiers`;
const boundary: Boundary = { frontier: 'boundary-a', name: 'Warehouse', description: 'Storage', use_adjustment_factors: true, use_empirical_factors: false };

describe('BoundaryFormDialogComponent', () => {
	let dialog: { close: jasmine.Spy; disableClose: boolean };

	function setup(data: Boundary | null) {
		TestBed.overrideProvider(MAT_DIALOG_DATA, { useValue: { projectId, boundary: data } });
		const fixture = TestBed.createComponent(BoundaryFormDialogComponent);
		fixture.detectChanges();
		return fixture.componentInstance;
	}

	beforeEach(async () => {
		dialog = { close: jasmine.createSpy('close'), disableClose: false };
		await TestBed.configureTestingModule({
			imports: [BoundaryFormDialogComponent],
			providers: [provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations(),
				{ provide: MAT_DIALOG_DATA, useValue: { projectId, boundary: null } },
				{ provide: MatDialogRef, useValue: dialog }],
		}).compileComponents();
	});

	afterEach(() => TestBed.inject(HttpTestingController).verify());

	it('validates the name and creates only within the selected project', () => {
		const component = setup(null);
		const http = TestBed.inject(HttpTestingController);
		component.save();
		expect(component.form.invalid).toBeTrue();
		http.expectNone(url);
		component.form.setValue({ name: '  Warehouse  ', description: '', use_adjustment_factors: true, use_empirical_factors: true });
		component.save();
		component.save();
		const request = http.expectOne(url);
		expect(request.request.method).toBe('POST');
		expect(request.request.body).toEqual({ name: 'Warehouse', description: null, use_adjustment_factors: true, use_empirical_factors: true });
		request.flush(boundary, { status: 201, statusText: 'Created' });
		expect(dialog.close).toHaveBeenCalledOnceWith(true);
	});

	it('pre-fills and updates the scoped boundary', () => {
		const component = setup(boundary);
		const http = TestBed.inject(HttpTestingController);
		expect(component.form.getRawValue()).toEqual({ name: 'Warehouse', description: 'Storage', use_adjustment_factors: true, use_empirical_factors: false });
		component.form.controls.name.setValue('Updated');
		component.form.controls.use_adjustment_factors.setValue(false);
		component.form.controls.use_empirical_factors.setValue(true);
		component.save();
		const request = http.expectOne(`${url}/${boundary.frontier}`);
		expect(request.request.method).toBe('PUT');
		expect(request.request.body).toEqual({ name: 'Updated', description: 'Storage', use_adjustment_factors: false, use_empirical_factors: true });
		request.flush({ ...boundary, name: 'Updated' });
		expect(dialog.close).toHaveBeenCalledOnceWith(true);
	});

	it('keeps the data and dialog open on a duplicate name', () => {
		const component = setup(null);
		const http = TestBed.inject(HttpTestingController);
		component.form.setValue({ name: 'Warehouse', description: 'Storage', use_adjustment_factors: false, use_empirical_factors: false });
		component.save();
		http.expectOne(url).flush({}, { status: 409, statusText: 'Conflict' });
		expect(component.error()).toContain('already exists in this project');
		expect(component.form.getRawValue()).toEqual({ name: 'Warehouse', description: 'Storage', use_adjustment_factors: false, use_empirical_factors: false });
		expect(dialog.close).not.toHaveBeenCalled();
		expect(component.saving()).toBeFalse();
	});
});
