import { DatePipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, DestroyRef, inject, OnInit, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { MatDialog, MatDialogModule } from '@angular/material/dialog';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatIconModule } from '@angular/material/icon';
import { MatInputModule } from '@angular/material/input';
import { MatPaginatorIntl, MatPaginatorModule, PageEvent } from '@angular/material/paginator';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { MatSnackBar, MatSnackBarModule } from '@angular/material/snack-bar';
import { MatTooltipModule } from '@angular/material/tooltip';
import { Subscription } from 'rxjs';
import { Project, ProjectsService } from '../../services/projects.service';
import { ProjectFormDialogComponent } from './project-form-dialog/project-form-dialog.component';
import { ProjectDeleteDialogComponent } from './project-delete-dialog/project-delete-dialog.component';

function createPaginatorIntl(): MatPaginatorIntl {
	const intl = new MatPaginatorIntl();
	intl.itemsPerPageLabel = $localize`:@@rowsPerPage:Rows per page:`;
	intl.nextPageLabel = $localize`:@@nextPage:Next page`;
	intl.previousPageLabel = $localize`:@@previousPage:Previous page`;
	intl.firstPageLabel = $localize`:@@firstPage:First page`;
	intl.lastPageLabel = $localize`:@@lastPage:Last page`;
	intl.getRangeLabel = (page, pageSize, length) => {
		if (length === 0 || pageSize === 0) {
			return $localize`:@@zeroOfTotal:0 of ${length}:total: records`;
		}
		const start = page * pageSize + 1;
		const end = Math.min(start + pageSize - 1, length);
		return $localize`:@@rangeOfTotal:${start}:start:–${end}:end: of ${length}:total: records`;
	};
	return intl;
}

@Component({
	selector: 'app-projects',
	imports: [DatePipe, MatButtonModule, MatDialogModule, MatFormFieldModule, MatIconModule, MatInputModule,
		MatPaginatorModule, MatProgressBarModule, MatSnackBarModule, MatTooltipModule],
	providers: [{ provide: MatPaginatorIntl, useFactory: createPaginatorIntl }],
	templateUrl: './projects.component.html',
	styleUrl: './projects.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ProjectsComponent implements OnInit {
	private readonly service = inject(ProjectsService);
	private readonly dialog = inject(MatDialog);
	private readonly snackBar = inject(MatSnackBar);
	private readonly destroyRef = inject(DestroyRef);
	private request?: Subscription;
	readonly projects = signal<Project[]>([]);
	readonly totalRecords = signal(0);
	readonly pageIndex = signal(0);
	readonly pageSize = signal(10);
	readonly searchTerm = signal('');
	readonly filter = signal('');
	readonly loading = signal(false);
	readonly error = signal(false);

	ngOnInit(): void {
		this.loadPage(0, this.pageSize());
	}

	search(): void {
		const name = this.searchTerm().trim();
		this.searchTerm.set(name);
		this.filter.set(name);
		this.totalRecords.set(0);
		this.projects.set([]);
		this.loadPage(0, this.pageSize());
	}

	clearSearch(): void {
		this.searchTerm.set('');
		this.search();
	}

	changePage(event: PageEvent): void {
		this.loadPage(event.pageIndex, event.pageSize);
	}

	retry(): void {
		this.loadPage(this.pageIndex(), this.pageSize());
	}

	editLabel(project: Project): string {
		return $localize`:@@editProjectNamed:Edit ${project.name}:name:`;
	}

	deleteLabel(project: Project): string {
		return $localize`:@@deleteProjectNamed:Delete ${project.name}:name:`;
	}

	openProjectForm(project: Project | null = null): void {
		const dialog = this.dialog.open<ProjectFormDialogComponent, Project | null, boolean>(ProjectFormDialogComponent, {
			data: project,
			width: '480px',
			maxWidth: 'calc(100vw - 32px)',
		});
		dialog.afterClosed().pipe(takeUntilDestroyed(this.destroyRef)).subscribe((saved) => {
			if (saved) {
				const message = project
					? $localize`:@@projectUpdated:Project updated.`
					: $localize`:@@projectCreatedSuccessfully:Project created.`;
				this.snackBar.open(message, undefined, { duration: 4000 });
				this.retry();
			}
		});
	}

	confirmDelete(project: Project): void {
		const dialog = this.dialog.open<ProjectDeleteDialogComponent, Project, boolean>(ProjectDeleteDialogComponent, {
			data: project,
			width: '440px',
			maxWidth: 'calc(100vw - 32px)',
		});
		dialog.afterClosed().pipe(takeUntilDestroyed(this.destroyRef)).subscribe((deleted) => {
			if (deleted) {
				this.snackBar.open($localize`:@@projectDeleted:Project deleted.`, undefined, { duration: 4000 });
				this.retry();
			}
		});
	}

	private loadPage(pageIndex: number, size: number): void {
		this.request?.unsubscribe();
		this.pageIndex.set(pageIndex);
		this.pageSize.set(size);
		this.loading.set(true);
		this.error.set(false);

		this.request = this.service.list(pageIndex + 1, size, this.filter()).pipe(
			takeUntilDestroyed(this.destroyRef),
		).subscribe({
			next: (result) => {
				const lastPageIndex = Math.max(0, Math.ceil(result.records / size) - 1);
				if (result.records > 0 && pageIndex > lastPageIndex) {
					this.loadPage(lastPageIndex, size);
					return;
				}
				this.projects.set(result.items);
				this.totalRecords.set(result.records);
				this.pageIndex.set(result.records === 0 ? 0 : result.index - 1);
				this.loading.set(false);
			},
			error: () => {
				this.error.set(true);
				this.loading.set(false);
			},
		});
	}
}
