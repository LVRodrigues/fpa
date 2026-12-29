import { HttpErrorResponse } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, DestroyRef, inject, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { FormControl, FormGroup, ReactiveFormsModule, Validators } from '@angular/forms';
import { MatButtonModule } from '@angular/material/button';
import { MatDialogModule } from '@angular/material/dialog';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatInputModule } from '@angular/material/input';
import { finalize } from 'rxjs';
import { PersonalDataService } from '../../services/personal-data.service';

@Component({
	imports: [ReactiveFormsModule, MatButtonModule, MatDialogModule, MatFormFieldModule, MatInputModule],
	templateUrl: './change-password.component.html',
	styleUrl: './change-password.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ChangePasswordComponent {
	private readonly service = inject(PersonalDataService);
	private readonly destroyRef = inject(DestroyRef);
	readonly busy = signal(false);
	readonly saved = signal(false);
	readonly error = signal('');
	readonly form = new FormGroup({
		current: new FormControl('', { nonNullable: true, validators: Validators.required }),
		password: new FormControl('', { nonNullable: true, validators: [Validators.required, Validators.pattern(/\S/)] }),
		confirmation: new FormControl('', { nonNullable: true, validators: Validators.required }),
	});

	save(): void {
		if (this.form.invalid || this.busy() || this.saved()) {
			return;
		}
		const { current, password, confirmation } = this.form.getRawValue();
		if (password !== confirmation) {
			this.error.set($localize`:@@passwordMismatch:The new passwords do not match.`);
			return;
		}
		if (current === password) {
			this.error.set($localize`:@@passwordSame:Choose a password different from your current one.`);
			return;
		}
		this.error.set('');
		this.busy.set(true);
		this.service.changePassword(current, password).pipe(
			takeUntilDestroyed(this.destroyRef),
			finalize(() => this.busy.set(false)),
		).subscribe({
			next: () => {
				this.form.reset();
				this.saved.set(true);
			},
			error: (response: HttpErrorResponse) => {
				this.form.controls.current.reset();
				this.error.set(this.message(response));
			},
		});
	}

	private message(response: HttpErrorResponse): string {
		switch (response.status) {
			case 400:
				return $localize`:@@passwordIncorrect:The current password is incorrect.`;
			case 401:
				return $localize`:@@projectSessionExpired:Your session has expired. Sign in again.`;
			case 403:
				return $localize`:@@passwordForbidden:Password changes are unavailable for this account.`;
			case 422:
				return $localize`:@@passwordInvalid:Choose another password that meets your organization’s requirements.`;
			default:
				return $localize`:@@passwordUnavailable:Could not confirm the password change.`;
		}
	}
}
