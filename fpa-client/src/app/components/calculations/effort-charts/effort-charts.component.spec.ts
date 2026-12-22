import { TestBed } from '@angular/core/testing';
import { BoundaryMeasurement, EffortEstimate } from '../../../services/function-points';
import { EffortChartsComponent } from './effort-charts.component';

const effort: EffortEstimate = { productivity: 10, base: 100, planning: 15, coordination: 20, testing: 20, deployment: 10, total: 165 };
const measurement = (id: string, estimate: EffortEstimate | null, enabled = true): BoundaryMeasurement => ({
	boundary: { frontier: id, name: id, description: null, use_empirical_factors: enabled },
	functions: [], incomplete: 0, countedPoints: 0, unadjusted: 0, multiplier: 1, adjusted: 0, effort: estimate,
});

describe('EffortChartsComponent', () => {
	it('filters the distribution by a selected boundary while retaining project comparison and unavailable rows', async () => {
		await TestBed.configureTestingModule({ imports: [EffortChartsComponent] }).compileComponents();
		const fixture = TestBed.createComponent(EffortChartsComponent);
		fixture.componentRef.setInput('measurements', [measurement('First', effort), measurement('Pending', null), measurement('Disabled', null, false)]);
		fixture.detectChanges();
		const element = fixture.nativeElement as HTMLElement;
		expect(element.querySelectorAll('.comparison-row').length).toBe(3);
		expect(element.querySelectorAll('.segment').length).toBe(5);
		expect(element.querySelector('.donut-center strong')?.textContent).toContain('165');
		const select = element.querySelector('select')!;
		select.value = 'Pending';
		select.dispatchEvent(new Event('change'));
		fixture.detectChanges();
		expect(element.querySelector('.empty')?.textContent).toContain('No effort estimate');
		expect(element.querySelectorAll('.comparison-row').length).toBe(3);
		(element.querySelector('.boundary-name') as HTMLButtonElement).click();
		fixture.detectChanges();
		expect(select.value).toBe('First');
		expect(element.querySelector('.donut-center strong')?.textContent).toContain('165');
		fixture.componentRef.setInput('projectView', false);
		fixture.componentRef.setInput('measurements', [measurement('First', effort)]);
		fixture.detectChanges();
		expect(element.querySelector('.comparison')).toBeNull();
		expect(element.querySelector('.activity-bars')).not.toBeNull();
	});
});
