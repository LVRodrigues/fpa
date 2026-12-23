import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { MAT_DIALOG_DATA, MatDialogModule, MatDialogRef } from '@angular/material/dialog';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { MatSliderModule } from '@angular/material/slider';
import { DecimalPipe } from '@angular/common';
import { concat, forkJoin, tap } from 'rxjs';
import { AdjustmentsService, Empirical, Factor, empiricalLabels, factorLabels, influences, influenceLabels } from '../../../services/adjustments.service';
import { Boundary } from '../../../services/boundaries.service';
import { FrontierCount, countName } from '../../../services/counts.service';
import { Project } from '../../../services/projects.service';

export interface AdjustmentsDialogData {
	project: Project;
	boundary: Boundary;
	count?: FrontierCount;
}

@Component({
	selector: 'app-adjustments-dialog',
	imports: [MatButtonModule, MatDialogModule, MatProgressBarModule, MatSliderModule, DecimalPipe],
	templateUrl: './adjustments-dialog.component.html',
	styleUrl: './adjustments-dialog.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AdjustmentsDialogComponent {
	private readonly service = inject(AdjustmentsService);
	private readonly destroyRef = inject(DestroyRef);
	private readonly dialog = inject<MatDialogRef<AdjustmentsDialogComponent>>(MatDialogRef);
	readonly data = inject<AdjustmentsDialogData>(MAT_DIALOG_DATA);
	readonly countName = countName;
	readonly readOnly = !!this.data.count?.closed_at;
	readonly factors = signal<Factor[]>([]);
	readonly empiricals = signal<Empirical[]>([]);
	private readonly savedFactors = signal<Factor[]>([]);
	private readonly savedEmpiricals = signal<Empirical[]>([]);
	readonly loading = signal(false);
	readonly loadError = signal(false);
	readonly saveError = signal(false);
	readonly saving = signal(false);
	readonly factorLabels = factorLabels;
	readonly empiricalLabels = empiricalLabels;
	readonly influenceLabels = influenceLabels;
	readonly total = computed(() => this.factors().reduce((sum, factor) => sum + this.level(factor), 0));
	readonly multiplier = computed(() => (this.data.count ?? this.data.boundary).use_adjustment_factors ? 0.65 + 0.01 * this.total() : 1);
	readonly changedFactors = computed(() => this.factors().filter(item =>
		item.influence !== this.savedFactors().find(saved => saved.factor === item.factor)?.influence));
	readonly changedEmpiricals = computed(() => this.empiricals().filter(item =>
		item.value !== this.savedEmpiricals().find(saved => saved.empirical === item.empirical)?.value));
	readonly dirty = computed(() => this.changedFactors().length > 0 || this.changedEmpiricals().length > 0);

	constructor() {
		this.load();
	}

	load(): void {
		this.loading.set(true);
		this.loadError.set(false);
		const { project, boundary } = this.data;
		forkJoin({
			factors: this.service.factors(project.project, boundary.frontier, this.data.count?.count_id),
			empiricals: this.service.empiricals(project.project, boundary.frontier, this.data.count?.count_id),
		}).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: ({ factors, empiricals }) => {
				const orderedFactors = Object.keys(factorLabels).flatMap(key => factors.items.filter(item => item.factor === key));
				const orderedEmpiricals = Object.keys(empiricalLabels).flatMap(key => empiricals.items.filter(item => item.empirical === key));
				this.factors.set(orderedFactors);
				this.savedFactors.set(orderedFactors);
				this.empiricals.set(orderedEmpiricals);
				this.savedEmpiricals.set(orderedEmpiricals);
				this.loading.set(false);
			},
			error: () => {
				this.loadError.set(true);
				this.loading.set(false);
			},
		});
	}

	level(factor: Factor): number {
		return influences.indexOf(factor.influence);
	}

	changeFactor(factor: Factor, value: number): void {
		this.factors.update(items => items.map(item => item.factor === factor.factor
			? { ...item, influence: influences[value] } : item));
	}

	changeEmpirical(empirical: Empirical, value: number): void {
		this.empiricals.update(items => items.map(item => item.empirical === empirical.empirical ? { ...item, value } : item));
	}

	save(): void {
		if (this.readOnly || this.saving() || !this.dirty()) {
			return;
		}
		const { project, boundary } = this.data;
		const requests = [
			...this.changedFactors().map(factor => this.service.updateFactor(project.project, boundary.frontier, factor, this.data.count?.count_id).pipe(
				tap(saved => this.savedFactors.update(items => items.map(item => item.factor === saved.factor ? saved : item))),
			)),
			...this.changedEmpiricals().map(empirical => this.service.updateEmpirical(project.project, boundary.frontier, empirical, this.data.count?.count_id).pipe(
				tap(saved => this.savedEmpiricals.update(items => items.map(item => item.empirical === saved.empirical ? saved : item))),
			)),
		];
		this.saving.set(true);
		this.saveError.set(false);
		this.dialog.disableClose = true;
		concat(...requests).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			complete: () => this.dialog.close(true),
			error: () => {
				this.saving.set(false);
				this.saveError.set(true);
				this.dialog.disableClose = false;
			},
		});
	}
}
