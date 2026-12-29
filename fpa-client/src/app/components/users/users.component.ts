import { HttpErrorResponse } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, DestroyRef, inject, OnInit, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatIconModule } from '@angular/material/icon';
import { MatInputModule } from '@angular/material/input';
import { MatPaginatorIntl, MatPaginatorModule, PageEvent } from '@angular/material/paginator';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { createPaginatorIntl } from '../../services/paginator-intl';
import { Member, UsersService } from '../../services/users.service';

@Component({
	selector: 'app-users',
	imports: [MatButtonModule, MatFormFieldModule, MatIconModule, MatInputModule,
		MatPaginatorModule, MatProgressBarModule],
	providers: [{ provide: MatPaginatorIntl, useFactory: createPaginatorIntl }],
	templateUrl: './users.component.html',
	styleUrl: './users.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class UsersComponent implements OnInit {
	private readonly service = inject(UsersService);
	private readonly destroyRef = inject(DestroyRef);
	private filter = '';
	private readonly labels: Record<string, string> = {
		users: $localize`:@@usersGroup:Users`,
		administrators: $localize`:@@administratorsGroup:Administrators`,
	};
	readonly members = signal<Member[]>([]);
	readonly searchTerm = signal('');
	readonly records = signal(0);
	readonly pageIndex = signal(0);
	readonly pageSize = signal(10);
	readonly selected = signal<Member | null>(null);
	readonly loading = signal(false);
	readonly saving = signal(false);
	readonly error = signal('');
	readonly success = signal('');

	ngOnInit(): void {
		this.load();
	}

	groupNames(member: Member): string {
		return member.groups.map(group => this.labels[group] ?? group).join(', ');
	}

	search(): void {
		this.filter = this.searchTerm().trim();
		this.searchTerm.set(this.filter);
		this.pageIndex.set(0);
		this.load();
	}

	clearSearch(): void {
		this.searchTerm.set('');
		this.search();
	}

	changePage(event: PageEvent): void {
		this.pageIndex.set(event.pageIndex);
		this.pageSize.set(event.pageSize);
		this.load();
	}

	load(): void {
		if (this.loading() || this.selected()) return;
		this.loading.set(true);
		this.error.set('');
		this.success.set('');
		this.service.list(this.pageIndex() + 1, this.pageSize(), this.filter)
			.pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
				next: page => {
					this.members.set(page.items);
					this.records.set(page.records);
					this.loading.set(false);
				},
				error: (response: HttpErrorResponse) => {
					this.loading.set(false);
					this.members.set([]);
					this.records.set(0);
					this.error.set(response.status === 403
						? $localize`:@@projectForbidden:Only organization administrators can perform this action.`
						: $localize`:@@usersLoadError:Could not load users. Please try again.`);
				},
			});
	}

	select(member: Member | null): void {
		if (this.saving() || member?.self) return;
		this.error.set('');
		this.success.set('');
		this.selected.set(member);
	}

	confirm(): void {
		const member = this.selected();
		if (!member || this.saving()) return;
		this.saving.set(true);
		this.error.set('');
		this.service.changeGroup(member).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: updated => {
				this.members.update(list => list.map(item => item.id === updated.id ? updated : item));
				this.saving.set(false);
				this.selected.set(null);
				this.success.set($localize`:@@userGroupChanged:Group updated for ${updated.username}:username:.`);
			},
			error: (response: HttpErrorResponse) => {
				this.saving.set(false);
				this.error.set(response.status === 409
					? $localize`:@@userGroupConflict:Check this user’s group and role assignments in Keycloak.`
					: $localize`:@@userGroupError:Could not confirm the change. Reload the list to check the current group.`);
			},
		});
	}
}
