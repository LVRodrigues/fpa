import { DatePipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, DestroyRef, inject, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { FormControl, FormGroup, ReactiveFormsModule, Validators } from '@angular/forms';
import { MatButtonModule } from '@angular/material/button';
import { MatCheckboxModule } from '@angular/material/checkbox';
import { MAT_DIALOG_DATA, MatDialogModule, MatDialogRef } from '@angular/material/dialog';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatInputModule } from '@angular/material/input';
import { MatSelectModule } from '@angular/material/select';
import { CountInput, CountsService, FrontierCount, countName, countStage } from '../../../services/counts.service';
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
	readonly sources = this.data.counts.filter(count => count.closed_at);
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

	chooseSource(id: string | null): void {
		const source = this.sources.find(count => count.count_id === id);
		if (source) this.form.patchValue({ use_adjustment_factors: source.use_adjustment_factors, use_empirical_factors: source.use_empirical_factors });
	}

	save(): void {
		if (this.saving() || this.form.invalid) { this.form.markAllAsTouched(); return; }
		const raw = this.form.getRawValue();
		const input: CountInput = { ...raw, source_count: raw.source_count || null, name: raw.name.trim(), stage: raw.stage.trim() };
		if (this.data.count && input.name === countName(this.data.count)) input.name = this.data.count.name;
		const { project, boundary, count } = this.data;
		this.saving.set(true);
		this.dialog.disableClose = true;
		this.error.set('');
		const request = count ? this.service.update(project, boundary.frontier, count.count_id, input) : this.service.create(project, boundary.frontier, input);
		request.pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: result => this.dialog.close(result),
			error: () => {
				this.saving.set(false);
				this.dialog.disableClose = false;
				this.error.set($localize`:@@countSaveError:Could not save the count. Check the count type, source and function references.`);
			},
		});
	}
}
