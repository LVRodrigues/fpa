import { HttpErrorResponse } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, DestroyRef, inject, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { FormControl, FormGroup, ReactiveFormsModule, Validators } from '@angular/forms';
import { MatButtonModule } from '@angular/material/button';
import { MAT_DIALOG_DATA, MatDialogModule, MatDialogRef } from '@angular/material/dialog';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatSelectModule } from '@angular/material/select';
import { MatInputModule } from '@angular/material/input';
import { COUNT_TYPES, CountType, countTypeLabels, Project, ProjectInput, ProjectsService } from '../../../services/projects.service';

@Component({
	selector: 'app-project-form-dialog',
	imports: [ReactiveFormsModule, MatButtonModule, MatDialogModule, MatFormFieldModule, MatInputModule, MatSelectModule],
	templateUrl: './project-form-dialog.component.html',
	styleUrl: './project-form-dialog.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ProjectFormDialogComponent {
	private readonly service = inject(ProjectsService);
	private readonly dialogRef = inject<MatDialogRef<ProjectFormDialogComponent, boolean>>(MatDialogRef);
	private readonly destroyRef = inject(DestroyRef);
	readonly project = inject<Project | null>(MAT_DIALOG_DATA);
	readonly countTypes = COUNT_TYPES;
	readonly countTypeLabels = countTypeLabels;
	readonly saving = signal(false);
	readonly error = signal('');
	readonly form = new FormGroup({
		name: new FormControl(this.project?.name ?? '', {
			nonNullable: true,
			validators: [Validators.required, Validators.pattern(/\S/), Validators.maxLength(255)],
		}),
		description: new FormControl(this.project?.description ?? '', { nonNullable: true }),
		count_type: new FormControl<CountType>(this.project?.count_type ?? 'application', { nonNullable: true }),
	});

	save(): void {
		if (this.saving()) {
			return;
		}
		if (this.form.invalid) {
			this.form.markAllAsTouched();
			return;
		}

		const { name, description, count_type } = this.form.getRawValue();
		const input: ProjectInput = { name: name.trim(), description: description.trim() || null, count_type };
		this.error.set('');
		this.saving.set(true);
		this.dialogRef.disableClose = true;
		const request = this.project ? this.service.update(this.project.project, input) : this.service.create(input);
		request.pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: () => this.dialogRef.close(true),
			error: (response: HttpErrorResponse) => {
				this.saving.set(false);
				this.dialogRef.disableClose = false;
				if (response.status === 409) {
					this.error.set($localize`:@@projectNameDuplicated:A project with this name already exists.`);
				} else if (response.status === 406) {
					this.error.set($localize`:@@countTypeIncompatible:Reclassify functions with actions incompatible with the selected count type before changing it.`);
				} else if (response.status === 404) {
					this.error.set($localize`:@@projectNotFound:This project no longer exists.`);
				} else if (response.status === 403) {
					this.error.set($localize`:@@projectForbidden:Only the project owner or an organization administrator can edit or delete this project.`);
				} else if (response.status === 401) {
					this.error.set($localize`:@@projectSessionExpired:Your session has expired. Sign in again.`);
				} else {
					this.error.set($localize`:@@projectSaveError:Could not save the project. Please try again.`);
				}
			},
		});
	}
}
