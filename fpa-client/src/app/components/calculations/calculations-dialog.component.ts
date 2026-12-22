import { DecimalPipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, DestroyRef, inject, LOCALE_ID, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { MAT_DIALOG_DATA, MatDialogModule } from '@angular/material/dialog';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { map } from 'rxjs';
import { Boundary } from '../../services/boundaries.service';
import { CalculationsService } from '../../services/calculations.service';
import { BoundaryMeasurement, complexityLabels, consolidateBoundaries } from '../../services/function-points';
import { Project } from '../../services/projects.service';
import { EffortChartsComponent } from './effort-charts/effort-charts.component';

export interface CalculationsDialogData {
	project: Project;
	boundary?: Boundary;
}

@Component({
	selector: 'app-calculations-dialog',
	imports: [DecimalPipe, MatButtonModule, MatDialogModule, MatProgressBarModule, EffortChartsComponent],
	templateUrl: './calculations-dialog.component.html',
	styleUrl: './calculations-dialog.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CalculationsDialogComponent {
	private readonly service = inject(CalculationsService);
	private readonly destroyRef = inject(DestroyRef);
	private readonly locale = inject(LOCALE_ID);
	readonly data = inject<CalculationsDialogData>(MAT_DIALOG_DATA);
	readonly measurements = signal<BoundaryMeasurement[]>([]);
	readonly summary = computed(() => consolidateBoundaries(this.measurements()));
	readonly loading = signal(false);
	readonly error = signal(false);
	readonly exporting = signal(false);
	readonly exportError = signal(false);
	readonly complexityLabels = complexityLabels;

	constructor() {
		this.load();
	}

	async exportPdf(): Promise<void> {
		if (this.loading() || this.error() || this.exporting()) return;
		this.exporting.set(true);
		this.exportError.set(false);
		try {
			const { downloadCalculationReport } = await import('./reports/pdf-download');
			await downloadCalculationReport({
				project: this.data.project,
				boundary: this.data.boundary,
				measurements: this.measurements(),
			}, this.locale);
		} catch {
			this.exportError.set(true);
		} finally {
			this.exporting.set(false);
		}
	}

	load(): void {
		this.loading.set(true);
		this.error.set(false);
		const { project, boundary } = this.data;
		const request = boundary
			? this.service.boundary(project.project, boundary).pipe(map(result => [result]))
			: this.service.project(project.project);
		request.pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: result => {
				this.measurements.set(result);
				this.loading.set(false);
			},
			error: () => {
				this.error.set(true);
				this.loading.set(false);
			},
		});
	}
}
