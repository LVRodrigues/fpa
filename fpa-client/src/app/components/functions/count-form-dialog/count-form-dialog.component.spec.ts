import { provideHttpClient } from '@angular/common/http';
import { provideHttpClientTesting, HttpTestingController } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { MAT_DIALOG_DATA, MatDialogRef } from '@angular/material/dialog';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { environment } from '../../../../environments/environment';
import { FrontierCount } from '../../../services/counts.service';
import { CountFormData, CountFormDialogComponent } from './count-form-dialog.component';

const application: FrontierCount = {
	count_id: 'application-final', frontier: 'boundary-a', name: 'Application', stage: 'R1',
	count_type: 'application', generated_application: true, created_at: '2026-01-02T00:00:00Z',
	closed_at: '2026-01-02T00:00:00Z', use_adjustment_factors: true, use_empirical_factors: false,
};
const development: FrontierCount = { ...application, count_id: 'development-final', count_type: 'development', generated_application: false, name: 'Delivery' };
const enhancement: FrontierCount = { ...development, count_id: 'enhancement-final', count_type: 'enhancement' };
const draft: FrontierCount = { ...application, count_id: 'application-draft', closed_at: null, generated_application: false };
const manual: FrontierCount = { ...application, count_id: 'application-manual', generated_application: false };
const data: CountFormData = {
	project: 'project-a', boundary: { frontier: 'boundary-a', name: 'Boundary', description: null },
	defaultType: 'application', count: null,
	counts: [application, development, enhancement, draft, manual, { ...manual, count_id: 'other-frontier', frontier: 'boundary-b' }],
};
const url = `${environment.apiBaseUrl}/projects/project-a/frontiers/boundary-a/counts`;

describe('CountFormDialogComponent', () => {
	function setup(input: CountFormData = data) {
		TestBed.overrideProvider(MAT_DIALOG_DATA, { useValue: input });
		const fixture = TestBed.createComponent(CountFormDialogComponent);
		fixture.detectChanges();
		return fixture.componentInstance;
	}

	beforeEach(async () => {
		await TestBed.configureTestingModule({
			imports: [CountFormDialogComponent],
			providers: [
				provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations(),
				{ provide: MAT_DIALOG_DATA, useValue: data },
				{ provide: MatDialogRef, useValue: { close: jasmine.createSpy('close'), disableClose: false } },
			],
		}).compileComponents();
	});

	afterEach(() => TestBed.inject(HttpTestingController).verify());

	it('offers only finalized application counts of this boundary for enhancement', () => {
		const component = setup({ ...data, defaultType: 'enhancement' });
		expect(component.sources().map(source => source.count_id)).toEqual(['application-final', 'application-manual']);
		component.form.controls.name.setValue('Release 2');
		component.form.controls.source_count.setValue('application-final');
		component.save();
		const request = TestBed.inject(HttpTestingController).expectOne(url);
		expect(request.request.body.source_count).toBe('application-final');
		request.flush({ ...enhancement, closed_at: null }, { status: 201, statusText: 'Created' });
	});

	it('requires an application baseline before submitting a new enhancement', () => {
		const component = setup({ ...data, defaultType: 'enhancement' });
		component.form.controls.name.setValue('Release 2');
		expect(component.form.controls.source_count.hasError('required')).toBeTrue();
		component.save();
		TestBed.inject(HttpTestingController).expectNone(url);
		expect(component.form.controls.source_count.touched).toBeTrue();
		component.form.controls.source_count.setValue(application.count_id);
		expect(component.form.valid).toBeTrue();
	});

	it('allows a manual application inventory when no finalized application exists', () => {
		const component = setup({ ...data, defaultType: 'enhancement', counts: [development, draft] });
		expect(component.sources()).toEqual([]);
		component.form.controls.name.setValue('Initial inventory');
		component.save();
		TestBed.inject(HttpTestingController).expectNone(url);
		component.form.controls.count_type.setValue('application');
		expect(component.form.valid).toBeTrue();
		component.save();
		const request = TestBed.inject(HttpTestingController).expectOne(url);
		expect(request.request.body.count_type).toBe('application');
		expect(request.request.body.source_count).toBeNull();
		request.flush(draft, { status: 201, statusText: 'Created' });
	});

	it('clears an incompatible selected source when switching to enhancement', () => {
		const component = setup();
		expect(component.sources().map(source => source.count_id)).toContain('development-final');
		component.form.controls.source_count.setValue('development-final');
		component.chooseSource('development-final');
		component.form.controls.count_type.setValue('enhancement');
		expect(component.form.controls.source_count.value).toBe('');
		component.form.controls.name.setValue('Release 2');
		component.form.controls.source_count.setValue('development-final');
		component.save();
		TestBed.inject(HttpTestingController).expectNone(url);
		expect(component.error()).toBeTruthy();
	});

	it('retains editing of an existing legacy enhancement', () => {
		const legacy = { ...enhancement, closed_at: null, source_count: development.count_id };
		const component = setup({ ...data, count: legacy });
		expect(component.canSelectType('enhancement')).toBeTrue();
	});
	it('prevents changing a draft with an incompatible source to enhancement', () => {
		const existing = { ...draft, source_count: development.count_id };
		const component = setup({ ...data, count: existing });
		expect(component.canSelectType('enhancement')).toBeFalse();
	});

	it('prevents converting an existing source-less application draft into an enhancement', () => {
		const component = setup({ ...data, count: draft });
		expect(component.canSelectType('enhancement')).toBeFalse();
	});

});
