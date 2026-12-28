import { DatePipe, NgTemplateOutlet } from '@angular/common';
import { HttpErrorResponse } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, DestroyRef, inject, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { FormControl, FormGroup, ReactiveFormsModule, Validators } from '@angular/forms';
import { MatButtonModule } from '@angular/material/button';
import { MatDialogModule } from '@angular/material/dialog';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatIconModule } from '@angular/material/icon';
import { MatInputModule } from '@angular/material/input';
import { finalize, Observable } from 'rxjs';
import { ContactInput, PersonalData, PersonalDataService } from '../../services/personal-data.service';

const nameValidators = [Validators.required, Validators.pattern(/\S/), Validators.maxLength(255)];

@Component({
	selector: 'app-personal-data',
	imports: [DatePipe, NgTemplateOutlet, ReactiveFormsModule, MatButtonModule, MatDialogModule, MatFormFieldModule, MatIconModule, MatInputModule],
	templateUrl: './personal-data.component.html',
	styleUrl: './personal-data.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PersonalDataComponent {
	private readonly service = inject(PersonalDataService);
	private readonly destroyRef = inject(DestroyRef);
	readonly profile = signal<PersonalData | null>(null);
	readonly busy = signal(false);
	readonly confirming = signal(false);
	readonly error = signal('');
	readonly saved = signal(false);
	readonly form = new FormGroup({
		first_name: new FormControl('', { nonNullable: true, validators: nameValidators }),
		last_name: new FormControl('', { nonNullable: true, validators: nameValidators }),
		email: new FormControl('', { nonNullable: true, validators: [Validators.required, Validators.email, Validators.maxLength(254)] }),
	});

	constructor() {
		this.load();
	}

	load(): void {
		this.run(this.service.read(), profile => {
			this.profile.set(profile);
			this.resetForm(profile);
		});
	}

	save(): void {
		if (this.form.invalid || !this.form.dirty) {
			this.form.markAllAsTouched();
			return;
		}
		const { first_name, last_name, email } = this.form.getRawValue();
		this.run(this.service.correct({
			first_name: first_name.trim(),
			last_name: last_name.trim(),
			email: email.trim(),
		}), details => {
			this.profile.update(profile => profile && { ...profile, ...details });
			this.resetForm(details);
			this.saved.set(true);
		});
	}

	private resetForm({ first_name, last_name, email }: ContactInput): void {
		this.form.reset({ first_name, last_name, email });
	}

	download(): void {
		this.run(this.service.exportData(), blob => {
			const url = URL.createObjectURL(blob);
			const link = document.createElement('a');
			link.href = url;
			link.download = 'fpa-personal-data.json';
			link.click();
			setTimeout(() => URL.revokeObjectURL(url), 1000);
		});
	}

	requestDeletion(): void {
		if (!this.confirming() || this.profile()?.deletion_request) {
			return;
		}
		this.run(this.service.requestDeletion(), receipt => {
			this.profile.update(profile => profile && { ...profile, deletion_request: receipt });
			this.confirming.set(false);
		});
	}

	private run<T>(request: Observable<T>, success: (result: T) => void): void {
		if (this.busy()) {
			return;
		}
		this.busy.set(true);
		this.error.set('');
		this.saved.set(false);
		request.pipe(takeUntilDestroyed(this.destroyRef), finalize(() => this.busy.set(false))).subscribe({
			next: success,
			error: (response: HttpErrorResponse) => {
				if (response.status === 401) {
					this.error.set($localize`:@@projectSessionExpired:Your session has expired. Sign in again.`);
				} else if (response.status === 403) {
					this.error.set($localize`:@@personalProfileDenied:You don’t have permission to access this profile.`);
				} else if (response.status === 422) {
					this.error.set($localize`:@@personalDataInvalid:Check your name and email address. The email address may already be in use.`);
				} else {
					this.error.set($localize`:@@personalDataError:Could not complete the request. Please try again.`);
				}
			},
		});
	}
}
