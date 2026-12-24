import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { MAT_DIALOG_DATA, MatDialogRef } from '@angular/material/dialog';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { environment } from '../../../../environments/environment';
import { AdjustmentsDialogComponent } from './adjustments-dialog.component';

const url = `${environment.apiBaseUrl}/projects/p/frontiers/b`;
const page = <T>(items: T[]) => ({ items, pages: 1, index: 1, size: items.length, records: items.length });

describe('AdjustmentsDialogComponent', () => {
	let http: HttpTestingController;
	let dialog: { close: jasmine.Spy; disableClose: boolean };

	function setup(methodEnabled = true, empiricalEnabled = methodEnabled) {
		TestBed.overrideProvider(MAT_DIALOG_DATA, { useValue: {
			project: { project: 'p', name: 'Project' },
			boundary: { frontier: 'b', name: 'Boundary', use_adjustment_factors: methodEnabled, use_empirical_factors: empiricalEnabled },
		} });
		const fixture = TestBed.createComponent(AdjustmentsDialogComponent);
		http = TestBed.inject(HttpTestingController);
		http.expectOne(`${url}/factors`).flush(page([{ factor: 'Performance', influence: 'Minimum' }]));
		http.expectOne(`${url}/empiricals`).flush(page([{ empirical: 'Productivity', value: 14 }, { empirical: 'Testing', value: 20 }]));
		fixture.detectChanges();
		return fixture;
	}

	beforeEach(async () => {
		dialog = { close: jasmine.createSpy('close'), disableClose: false };
		await TestBed.configureTestingModule({
			imports: [AdjustmentsDialogComponent],
			providers: [
				provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations(),
				{ provide: MAT_DIALOG_DATA, useValue: null },
				{ provide: MatDialogRef, useValue: dialog },
			],
		}).compileComponents();
	});

	afterEach(() => http.verify());

	it('displays the influence and computes the multiplier and empirical ranges', () => {
		const fixture = setup();
		const component = fixture.componentInstance;
		expect(component.total()).toBe(1);
		expect(component.multiplier()).toBeCloseTo(0.66);
		component.changeFactor(component.factors()[0], 5);
		expect(component.total()).toBe(5);
		expect(component.multiplier()).toBeCloseTo(0.70);
		const inputs = fixture.nativeElement.querySelectorAll('input[type=range]');
		expect(inputs[0].max).toBe('5');
		expect(inputs[1].min).toBe('1');
		expect(inputs[1].max).toBe('50');
		expect(inputs[2].max).toBe('100');
	});

	it('preserves stored values and applies a neutral multiplier when disabled', () => {
		const fixture = setup(false);
		const component = fixture.componentInstance;
		expect(component.total()).toBe(1);
		expect(component.multiplier()).toBe(1);
		expect(component.empiricals()[0].value).toBe(14);
		expect(Array.from(fixture.nativeElement.querySelectorAll('input[type=range]')).every(input => (input as HTMLInputElement).disabled)).toBeTrue();
		component.save();
		http.expectNone(req => req.method === 'PUT');
	});

	it('enables each factor group independently for the selected boundary', () => {
		const fixture = setup(false, true);
		const inputs = fixture.nativeElement.querySelectorAll('input[type=range]');
		expect(inputs[0].disabled).toBeTrue();
		expect(inputs[1].disabled).toBeFalse();
		expect(inputs[2].disabled).toBeFalse();
		expect(fixture.componentInstance.multiplier()).toBe(1);
	});

	it('saves only modified values and retries a partial failure', () => {
		const component = setup().componentInstance;
		component.changeFactor(component.factors()[0], 5);
		component.changeEmpirical(component.empiricals()[0], 25);
		component.save();
		const factor = http.expectOne(`${url}/factors`);
		expect(factor.request.body).toEqual({ factor: 'Performance', influence: 'Strong' });
		factor.flush(factor.request.body);
		http.expectOne(`${url}/empiricals`).flush({}, { status: 503, statusText: 'Unavailable' });
		expect(component.saveError()).toBeTrue();
		expect(component.changedFactors()).toEqual([]);
		expect(component.changedEmpiricals().length).toBe(1);
		component.save();
		http.expectNone(`${url}/factors`);
		const empirical = http.expectOne(`${url}/empiricals`);
		expect(empirical.request.body).toEqual({ empirical: 'Productivity', value: 25 });
		empirical.flush(empirical.request.body);
		expect(dialog.close).toHaveBeenCalledWith(true);
	});
});
