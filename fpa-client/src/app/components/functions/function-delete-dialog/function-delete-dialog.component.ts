import { HttpErrorResponse } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, DestroyRef, inject, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { MAT_DIALOG_DATA, MatDialogModule, MatDialogRef } from '@angular/material/dialog';
import { FunctionRecord, FunctionsService, isDataFunction } from '../../../services/functions.service';

export interface FunctionDeleteDialogData {
	projectId: string;
	boundaryId: string;
	record: FunctionRecord;
	countId?: string;
	baselineRemoval?: boolean;
}

@Component({
	selector: 'app-function-delete-dialog',
	imports: [MatButtonModule, MatDialogModule],
	templateUrl: './function-delete-dialog.component.html',
	styleUrl: './function-delete-dialog.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FunctionDeleteDialogComponent {
	private readonly service = inject(FunctionsService);
	private readonly dialogRef = inject<MatDialogRef<FunctionDeleteDialogComponent, boolean>>(MatDialogRef);
	private readonly destroyRef = inject(DestroyRef);
	readonly data = inject<FunctionDeleteDialogData>(MAT_DIALOG_DATA);
	readonly dataFunction = isDataFunction(this.data.record);
	readonly deleting = signal(false);
	readonly error = signal('');

	remove(): void {
		if (this.deleting()) {
			return;
		}
		this.error.set('');
		this.deleting.set(true);
		this.dialogRef.disableClose = true;
		this.service.remove(this.data.projectId, this.data.boundaryId, this.data.record.id, this.data.countId).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: () => this.dialogRef.close(true),
			error: (response: HttpErrorResponse) => {
				this.deleting.set(false);
				this.dialogRef.disableClose = false;
				if (response.status === 412) {
					this.error.set($localize`:@@functionDeleteConstraints:This function has related records and cannot be deleted.`);
				} else if (response.status === 404) {
					this.error.set($localize`:@@functionNotFound:This function no longer exists.`);
				} else if (response.status === 401) {
					this.error.set($localize`:@@projectSessionExpired:Your session has expired. Sign in again.`);
				} else {
					this.error.set($localize`:@@functionDeleteError:Could not delete the function. Please try again.`);
				}
			},
		});
	}
}
