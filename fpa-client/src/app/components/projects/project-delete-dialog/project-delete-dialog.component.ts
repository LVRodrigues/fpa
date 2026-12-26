import { HttpErrorResponse } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, DestroyRef, inject, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { MAT_DIALOG_DATA, MatDialogModule, MatDialogRef } from '@angular/material/dialog';
import { Project, ProjectsService } from '../../../services/projects.service';

@Component({
	selector: 'app-project-delete-dialog',
	imports: [MatButtonModule, MatDialogModule],
	templateUrl: './project-delete-dialog.component.html',
	styleUrl: './project-delete-dialog.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ProjectDeleteDialogComponent {
	private readonly service = inject(ProjectsService);
	private readonly dialogRef = inject<MatDialogRef<ProjectDeleteDialogComponent, boolean>>(MatDialogRef);
	private readonly destroyRef = inject(DestroyRef);
	readonly project = inject<Project>(MAT_DIALOG_DATA);
	readonly deleting = signal(false);
	readonly error = signal('');

	remove(): void {
		if (this.deleting()) {
			return;
		}
		this.error.set('');
		this.deleting.set(true);
		this.dialogRef.disableClose = true;
		this.service.remove(this.project.project).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: () => this.dialogRef.close(true),
			error: (response: HttpErrorResponse) => {
				this.deleting.set(false);
				this.dialogRef.disableClose = false;
				if (response.status === 412) {
					this.error.set($localize`:@@projectDeleteConstraints:This project has related records and cannot be deleted.`);
				} else if (response.status === 404) {
					this.error.set($localize`:@@projectNotFound:This project no longer exists.`);
				} else if (response.status === 403) {
					this.error.set($localize`:@@projectForbidden:Only the project owner or an organization administrator can edit or delete this project.`);
				} else if (response.status === 401) {
					this.error.set($localize`:@@projectSessionExpired:Your session has expired. Sign in again.`);
				} else {
					this.error.set($localize`:@@projectDeleteError:Could not delete the project. Please try again.`);
				}
			},
		});
	}
}
