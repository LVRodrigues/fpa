import { DecimalPipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, signal } from '@angular/core';
import { BoundaryMeasurement } from '../../../services/function-points';
import { barWidth, effortComparison, effortGradient, summarizeEffort } from './effort-chart-data';

@Component({
	selector: 'app-effort-charts',
	imports: [DecimalPipe],
	templateUrl: './effort-charts.component.html',
	styleUrl: './effort-charts.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class EffortChartsComponent {
	readonly measurements = input.required<BoundaryMeasurement[]>();
	readonly projectView = input(true);
	readonly selectedBoundary = signal('');
	readonly scope = computed(() => {
		const boundary = this.selectedBoundary();
		return boundary ? this.measurements().filter(result => result.boundary.frontier === boundary) : this.measurements();
	});
	readonly breakdown = computed(() => summarizeEffort(this.scope()));
	readonly gradient = computed(() => effortGradient(this.breakdown()));
	readonly comparison = computed(() => effortComparison(this.measurements()));
	readonly maxActivity = computed(() => Math.max(0, ...this.breakdown().activities.map(activity => activity.hours)));
	readonly barWidth = barWidth;
}
