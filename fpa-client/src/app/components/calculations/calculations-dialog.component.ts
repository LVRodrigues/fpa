import { DatePipe, DecimalPipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, DestroyRef, inject, LOCALE_ID, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { MAT_DIALOG_DATA, MatDialogModule } from '@angular/material/dialog';
import { MatSelectModule } from '@angular/material/select';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatIconModule } from '@angular/material/icon';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { forkJoin, map, of, Subscription } from 'rxjs';
import { BoundaryCounts, CountsService, FrontierCount, countName, countStage } from '../../services/counts.service';
import { Boundary } from '../../services/boundaries.service';
import { CalculationsService } from '../../services/calculations.service';
import { BoundaryMeasurement, complexityLabels, consolidateBoundaries, countBreakdownKeys, countBreakdownLabels, countContribution } from '../../services/function-points';
import { countTypeLabels, Project } from '../../services/projects.service';
import { countActionLabels } from '../../services/functions.service';
import { EffortChartsComponent } from './effort-charts/effort-charts.component';

export interface CalculationsDialogData {
	project: Project;
	boundary?: Boundary;
	count?: FrontierCount;
}

@Component({
	selector: 'app-calculations-dialog',
	imports: [DatePipe, DecimalPipe, MatButtonModule, MatDialogModule, MatIconModule, MatProgressBarModule, EffortChartsComponent, MatSelectModule, MatFormFieldModule],
	templateUrl: './calculations-dialog.component.html',
	styleUrl: './calculations-dialog.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CalculationsDialogComponent {
	private readonly service = inject(CalculationsService);
	private readonly countsService = inject(CountsService);
	private request?: Subscription;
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
	readonly countTypeLabels = countTypeLabels;
	readonly countActionLabels = countActionLabels;
	readonly countSets = signal<BoundaryCounts[]>([]);
	readonly groupKey = signal('');
	readonly selections = signal<Record<string, string>>({});
	readonly countName = countName;
	readonly countStage = countStage;
	readonly groupOptions = computed(() => {
		const counts = this.countSets().flatMap(set => set.counts).sort((a, b) => b.created_at.localeCompare(a.created_at));
		return [...new Map(counts.map(count => [this.key(count), { key: this.key(count), type: count.count_type, stage: countStage(count) }])).values()];
	});
	readonly availableSets = computed(() => this.data.boundary ? this.countSets() : this.countSets().map(set => ({ ...set, counts: set.counts.filter(count => this.key(count) === this.groupKey()) })).filter(set => set.counts.length));
	readonly selectedCounts = computed(() => this.availableSets().flatMap(set => {
		const count = set.counts.find(item => item.count_id === this.selections()[set.boundary.frontier]);
		return count ? [{ boundary: set.boundary, count }] : [];
	}));
	readonly countType = computed(() => this.selectedCounts()[0]?.count.count_type ?? this.data.project.count_type ?? 'application');
	readonly countContribution = countContribution;
	readonly countBreakdownLabels = countBreakdownLabels;
	readonly countBreakdownKeys = computed(() => countBreakdownKeys(this.countType()));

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
				countType: this.countType(),
			}, this.locale);
		} catch {
			this.exportError.set(true);
		} finally {
			this.exporting.set(false);
		}
	}

	private key(count: FrontierCount): string {
		return JSON.stringify([count.count_type, count.stage.trim().toLowerCase()]);
	}

	load(): void {
		this.request?.unsubscribe();
		this.loading.set(true);
		this.error.set(false);
		const { project, boundary } = this.data;
		const request = boundary ? this.countsService.list(project.project, boundary.frontier).pipe(map(counts => [{ boundary, counts }])) : this.countsService.project(project.project);
		this.request = request.pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: sets => {
				this.countSets.set(sets);
				if (boundary) {
					const count = sets[0]?.counts.find(item => item.count_id === this.data.count?.count_id) ?? sets[0]?.counts[0];
					this.selections.set(count ? { [boundary.frontier]: count.count_id } : {});
					this.loadMeasurements();
				} else {
					this.selectGroup(this.groupOptions()[0]?.key ?? '');
				}
			},
			error: () => { this.loading.set(false); this.error.set(true); },
		});
	}

	selectGroup(key: string): void {
		this.groupKey.set(key);
		this.selections.set(Object.fromEntries(this.availableSets().map(set => [set.boundary.frontier, set.counts[0].count_id])));
		this.loadMeasurements();
	}

	selectCount(boundary: string, id: string): void {
		this.selections.update(current => ({ ...current, [boundary]: id }));
		this.loadMeasurements();
	}

	private loadMeasurements(): void {
		this.request?.unsubscribe();
		this.loading.set(true);
		this.error.set(false);
		this.measurements.set([]);
		const selections = this.selectedCounts();
		const request = selections.length ? forkJoin(selections.map(({ boundary, count }) => this.service.boundary(this.data.project.project, boundary, count.count_type, count))) : of([]);
		this.request = request.pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: result => { this.measurements.set(result); this.loading.set(false); },
			error: () => { this.loading.set(false); this.error.set(true); },
		});
	}
}
