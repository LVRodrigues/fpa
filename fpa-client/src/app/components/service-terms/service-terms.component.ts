import { DatePipe } from '@angular/common';
import { HttpErrorResponse } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, DestroyRef, inject, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { ServiceTerms, ServiceTermsService } from '../../services/service-terms.service';

@Component({
	imports: [DatePipe, MatButtonModule, RouterLink],
	templateUrl: './service-terms.component.html',
	styleUrl: './service-terms.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ServiceTermsComponent {
	private readonly service = inject(ServiceTermsService);
	private readonly router = inject(Router);
	private readonly route = inject(ActivatedRoute);
	private readonly destroyRef = inject(DestroyRef);
	readonly terms = signal<ServiceTerms | null>(null);
	readonly busy = signal(false);
	readonly failed = signal(false);
	readonly changed = signal(false);

	constructor() {
		this.load();
	}

	load(): void {
		this.busy.set(true);
		this.failed.set(false);
		this.terms.set(null);
		this.service.current().pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: terms => {
				this.terms.set(terms);
				this.busy.set(false);
			},
			error: () => this.showError(),
		});
	}

	accept(terms: ServiceTerms): void {
		if (this.busy() || !terms.acceptance_required) {
			return;
		}
		this.busy.set(true);
		this.failed.set(false);
		this.service.accept(terms.text_id).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: () => this.continue(),
			error: (error: HttpErrorResponse) => {
				if (error.status === 409) {
					this.changed.set(true);
					this.load();
				} else {
					this.showError();
				}
			},
		});
	}

	continue(): void {
		const destination = this.route.snapshot.queryParamMap.get('returnTo') ?? '';
		const target = /^\/(home|users|projects)(?:[/?#]|$)/.test(destination) ? destination : '/home';
		void this.router.navigateByUrl(target, { replaceUrl: true });
	}

	private showError(): void {
		this.failed.set(true);
		this.busy.set(false);
	}
}
