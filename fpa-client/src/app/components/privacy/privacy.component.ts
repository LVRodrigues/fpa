import { DatePipe } from '@angular/common';
import { HttpErrorResponse } from '@angular/common/http';
import { afterNextRender, ChangeDetectionStrategy, Component, computed, DestroyRef, ElementRef, inject, signal, viewChild } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { OidcSecurityService } from 'angular-auth-oidc-client';
import { catchError, combineLatest, distinctUntilChanged, EMPTY, map, startWith, Subject, switchMap } from 'rxjs';
import { PrivacyPolicy, PrivacyPolicyService } from '../../services/privacy-policy.service';

@Component({
	imports: [DatePipe, MatButtonModule],
	templateUrl: './privacy.component.html',
	styleUrl: './privacy.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush
})
export class PrivacyComponent {
	private readonly heading = viewChild.required<ElementRef<HTMLHeadingElement>>('heading');
	private readonly service = inject(PrivacyPolicyService);
	private readonly destroyRef = inject(DestroyRef);
	private readonly reload = new Subject<void>();
	readonly authenticated = signal(false);
	readonly policy = signal<PrivacyPolicy | null>(null);
	readonly busy = signal(true);
	readonly failed = signal(false);
	readonly changed = signal(false);
	readonly sections = computed(() => {
		const [intro, ...sections] = (this.policy()?.body ?? '').split('\n\n');
		return {
			intro,
			items: sections.map(section => {
				const [title, ...paragraphs] = section.split('\n');
				return { title, paragraphs };
			}),
		};
	});

	constructor() {
		afterNextRender(() => this.heading().nativeElement.focus());
		const session = inject(OidcSecurityService).isAuthenticated$.pipe(
			map(state => state.isAuthenticated),
			distinctUntilChanged(),
		);
		combineLatest([session, this.reload.pipe(startWith(undefined))]).pipe(
			switchMap(([authenticated]) => {
				this.authenticated.set(authenticated);
				this.busy.set(true);
				this.failed.set(false);
				this.policy.set(null);
				return this.service.current(authenticated).pipe(
					catchError(() => {
						this.showError();
						return EMPTY;
					}),
				);
			}),
			takeUntilDestroyed(this.destroyRef),
		).subscribe(policy => {
			this.policy.set(policy);
			this.busy.set(false);
		});
	}

	load(): void {
		this.reload.next();
	}

	acknowledge(policy: PrivacyPolicy): void {
		if (this.busy() || !this.authenticated() || policy.acknowledged_at) {
			return;
		}
		this.busy.set(true);
		this.failed.set(false);
		this.service.acknowledge(policy.text_id).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: () => {
				this.changed.set(false);
				this.load();
			},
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

	private showError(): void {
		this.failed.set(true);
		this.busy.set(false);
	}
}
