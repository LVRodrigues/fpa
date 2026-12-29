import { HttpErrorResponse } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, DestroyRef, inject, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { MAT_DIALOG_DATA, MatDialogModule, MatDialogRef } from '@angular/material/dialog';
import { Boundary, BoundariesService } from '../../../services/boundaries.service';

export interface BoundaryDeleteDialogData {
	projectId: string;
	boundary: Boundary;
}

@Component({
	selector: 'app-boundary-delete-dialog',
	imports: [MatButtonModule, MatDialogModule],
	templateUrl: './boundary-delete-dialog.component.html',
	styleUrl: './boundary-delete-dialog.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BoundaryDeleteDialogComponent {
	private readonly service = inject(BoundariesService);
	private readonly dialogRef = inject<MatDialogRef<BoundaryDeleteDialogComponent, boolean>>(MatDialogRef);
	private readonly destroyRef = inject(DestroyRef);
	readonly data = inject<BoundaryDeleteDialogData>(MAT_DIALOG_DATA);
	readonly boundary = this.data.boundary;
	readonly deleting = signal(false);
	readonly error = signal('');

	remove(): void {
		if (this.deleting()) {
			return;
		}
		this.error.set('');
		this.deleting.set(true);
		this.dialogRef.disableClose = true;
		this.service.remove(this.data.projectId, this.boundary.frontier).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: () => this.dialogRef.close(true),
			error: (response: HttpErrorResponse) => {
				this.deleting.set(false);
				this.dialogRef.disableClose = false;
				if (response.status === 412) {
					this.error.set($localize`:@@boundaryDeleteConstraints:This boundary has related records and cannot be deleted.`);
				} else if (response.status === 404) {
					this.error.set($localize`:@@boundaryNotFound:This boundary no longer exists.`);
				} else if (response.status === 403) {
					this.error.set($localize`:@@projectForbidden:Only organization administrators can perform this action.`);
				} else if (response.status === 401) {
					this.error.set($localize`:@@projectSessionExpired:Your session has expired. Sign in again.`);
				} else {
					this.error.set($localize`:@@boundaryDeleteError:Could not delete the boundary. Please try again.`);
				}
			},
		});
	}
}
