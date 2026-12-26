import { HttpErrorResponse } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, DestroyRef, inject, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { FormControl, FormGroup, ReactiveFormsModule, Validators } from '@angular/forms';
import { MatButtonModule } from '@angular/material/button';
import { MAT_DIALOG_DATA, MatDialogModule, MatDialogRef } from '@angular/material/dialog';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatCheckboxModule } from '@angular/material/checkbox';
import { MatInputModule } from '@angular/material/input';
import { Boundary, BoundaryInput, BoundariesService } from '../../../services/boundaries.service';

export interface BoundaryFormDialogData {
	projectId: string;
	boundary: Boundary | null;
}

@Component({
	selector: 'app-boundary-form-dialog',
	imports: [ReactiveFormsModule, MatButtonModule, MatDialogModule, MatFormFieldModule, MatInputModule, MatCheckboxModule],
	templateUrl: './boundary-form-dialog.component.html',
	styleUrl: './boundary-form-dialog.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BoundaryFormDialogComponent {
	private readonly service = inject(BoundariesService);
	private readonly dialogRef = inject<MatDialogRef<BoundaryFormDialogComponent, boolean>>(MatDialogRef);
	private readonly destroyRef = inject(DestroyRef);
	readonly data = inject<BoundaryFormDialogData>(MAT_DIALOG_DATA);
	readonly boundary = this.data.boundary;
	readonly saving = signal(false);
	readonly error = signal('');
	readonly form = new FormGroup({
		name: new FormControl(this.boundary?.name ?? '', {
			nonNullable: true,
			validators: [Validators.required, Validators.pattern(/\S/), Validators.maxLength(255)],
		}),
		description: new FormControl(this.boundary?.description ?? '', { nonNullable: true }),
		use_adjustment_factors: new FormControl(this.boundary?.use_adjustment_factors ?? false, { nonNullable: true }),
		use_empirical_factors: new FormControl(this.boundary?.use_empirical_factors ?? false, { nonNullable: true }),
	});

	save(): void {
		if (this.saving()) {
			return;
		}
		if (this.form.invalid) {
			this.form.markAllAsTouched();
			return;
		}

		const { name, description, use_adjustment_factors, use_empirical_factors } = this.form.getRawValue();
		const input: BoundaryInput = { name: name.trim(), description: description.trim() || null, use_adjustment_factors, use_empirical_factors };
		this.error.set('');
		this.saving.set(true);
		this.form.disable();
		this.dialogRef.disableClose = true;
		const request = this.boundary ? this.service.update(this.data.projectId, this.boundary.frontier, input) : this.service.create(this.data.projectId, input);
		request.pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: () => this.dialogRef.close(true),
			error: (response: HttpErrorResponse) => {
				this.saving.set(false);
				this.form.enable();
				this.dialogRef.disableClose = false;
				if (response.status === 409) {
					this.error.set($localize`:@@boundaryNameDuplicated:A boundary with this name already exists in this project.`);
				} else if (response.status === 404) {
					this.error.set($localize`:@@boundaryNotFound:This boundary no longer exists.`);
				} else if (response.status === 403) {
					this.error.set($localize`:@@projectForbidden:Only organization administrators can perform this action.`);
				} else if (response.status === 401) {
					this.error.set($localize`:@@projectSessionExpired:Your session has expired. Sign in again.`);
				} else {
					this.error.set($localize`:@@boundarySaveError:Could not save the boundary. Please try again.`);
				}
			},
		});
	}
}
