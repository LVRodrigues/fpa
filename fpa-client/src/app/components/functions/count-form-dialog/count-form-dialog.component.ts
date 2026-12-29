import { DatePipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, DestroyRef, inject, signal } from '@angular/core';
import { takeUntilDestroyed, toSignal } from '@angular/core/rxjs-interop';
import { FormControl, FormGroup, ReactiveFormsModule, Validators } from '@angular/forms';
import { MatButtonModule } from '@angular/material/button';
import { MatCheckboxModule } from '@angular/material/checkbox';
import { MAT_DIALOG_DATA, MatDialogModule, MatDialogRef } from '@angular/material/dialog';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatInputModule } from '@angular/material/input';
import { MatSelectModule } from '@angular/material/select';
import { CountInput, CountsService, FrontierCount, countName, countStage, isApplicationBaseline } from '../../../services/counts.service';
import { COUNT_TYPES, CountType, countTypeLabels } from '../../../services/projects.service';
import { Boundary } from '../../../services/boundaries.service';

export interface CountFormData {
	project: string;
	boundary: Boundary;
	defaultType: CountType;
	count: FrontierCount | null;
	counts: FrontierCount[];
}

@Component({
	selector: 'app-count-form-dialog',
	imports: [DatePipe, ReactiveFormsModule, MatButtonModule, MatCheckboxModule, MatDialogModule, MatFormFieldModule, MatInputModule, MatSelectModule],
	templateUrl: './count-form-dialog.component.html',
	styleUrl: './count-form-dialog.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CountFormDialogComponent {
	private readonly service = inject(CountsService);
	private readonly dialog = inject<MatDialogRef<CountFormDialogComponent, FrontierCount>>(MatDialogRef);
	private readonly destroyRef = inject(DestroyRef);
	readonly data = inject<CountFormData>(MAT_DIALOG_DATA);
	readonly countName = countName;
	readonly countStage = countStage;
	readonly types = COUNT_TYPES;
	readonly typeLabels = countTypeLabels;
	readonly saving = signal(false);
	readonly error = signal('');
	readonly form = new FormGroup({
		name: new FormControl(this.data.count ? countName(this.data.count) : '', { nonNullable: true, validators: [Validators.required, Validators.pattern(/\S/), Validators.maxLength(255)] }),
		stage: new FormControl(this.data.count?.stage ?? '', { nonNullable: true, validators: [Validators.maxLength(255)] }),
		count_type: new FormControl<CountType>(this.data.count?.count_type ?? this.data.defaultType, { nonNullable: true }),
		use_adjustment_factors: new FormControl(this.data.count?.use_adjustment_factors ?? this.data.boundary.use_adjustment_factors ?? false, { nonNullable: true }),
		use_empirical_factors: new FormControl(this.data.count?.use_empirical_factors ?? this.data.boundary.use_empirical_factors ?? false, { nonNullable: true }),
		source_count: new FormControl('', { nonNullable: true }),
	});

	readonly countType = toSignal(this.form.controls.count_type.valueChanges, { initialValue: this.form.controls.count_type.value });
	readonly sources = computed(() => this.data.counts.filter(count =>
		count.frontier === this.data.boundary.frontier && count.closed_at &&
		(this.countType() !== 'enhancement' || isApplicationBaseline(count)),
	));

	constructor() {
		this.updateBaselineRequirement();
		this.form.controls.count_type.valueChanges.pipe(takeUntilDestroyed(this.destroyRef)).subscribe(() => {
			this.updateBaselineRequirement();
			const selected = this.form.controls.source_count.value;
			if (selected && !this.sources().some(source => source.count_id === selected)) {
				this.form.patchValue({
					source_count: '',
					use_adjustment_factors: this.data.boundary.use_adjustment_factors ?? false,
					use_empirical_factors: this.data.boundary.use_empirical_factors ?? false,
				});
			}
		});
	}

	private updateBaselineRequirement(): void {
		const source = this.form.controls.source_count;
		source.setValidators(!this.data.count && this.countType() === 'enhancement' ? Validators.required : null);
		source.updateValueAndValidity({ emitEvent: false });
	}

	canSelectType(type: CountType): boolean {
		const count = this.data.count;
		if (type !== 'enhancement' || !count || count.count_type === 'enhancement') return true;
		return this.data.counts.some(source => source.count_id === count.source_count && source.frontier === this.data.boundary.frontier && isApplicationBaseline(source));
	}

	chooseSource(id: string | null): void {
		const source = this.sources().find(count => count.count_id === id);
		if (source) this.form.patchValue({ use_adjustment_factors: source.use_adjustment_factors, use_empirical_factors: source.use_empirical_factors });
	}

	save(): void {
		if (this.saving() || this.form.invalid) { this.form.markAllAsTouched(); return; }
		const raw = this.form.getRawValue();
		if (!this.canSelectType(raw.count_type) || (!this.data.count && raw.source_count && !this.sources().some(source => source.count_id === raw.source_count))) {
			this.error.set($localize`:@@invalidCountBaseline:Select a finalized application count as the enhancement baseline.`);
			return;
		}
		const input: CountInput = { ...raw, source_count: raw.source_count || null, name: raw.name.trim(), stage: raw.stage.trim() };
		if (this.data.count && input.name === countName(this.data.count)) input.name = this.data.count.name;
		const { project, boundary, count } = this.data;
		this.saving.set(true);
		this.dialog.disableClose = true;
		this.error.set('');
		const request = count ? this.service.update(project, boundary.frontier, count.count_id, input) : this.service.create(project, boundary.frontier, input);
		request.pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: result => this.dialog.close(result),
			error: response => {
				this.saving.set(false);
				this.dialog.disableClose = false;
				this.error.set(response.status === 403
					? $localize`:@@projectForbidden:Only organization administrators can perform this action.`
					: $localize`:@@countSaveError:Could not save the count. Check the count type, source and function references.`);
			},
		});
	}
}
