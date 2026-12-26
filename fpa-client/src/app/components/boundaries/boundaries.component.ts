import { HttpErrorResponse } from '@angular/common/http';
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
import { ActivatedRoute, RouterLink } from '@angular/router';
import { distinctUntilChanged, firstValueFrom, map, Subscription } from 'rxjs';
import { Boundary, BoundariesService } from '../../services/boundaries.service';
import { CountsService } from '../../services/counts.service';
import { Project, ProjectsService } from '../../services/projects.service';
import { createPaginatorIntl } from '../../services/paginator-intl';
import { BoundaryFormDialogComponent, BoundaryFormDialogData } from './boundary-form-dialog/boundary-form-dialog.component';
import { BoundaryDeleteDialogComponent, BoundaryDeleteDialogData } from './boundary-delete-dialog/boundary-delete-dialog.component';

@Component({
	selector: 'app-boundaries',
	imports: [MatButtonModule, MatDialogModule, MatFormFieldModule, MatIconModule, MatInputModule,
		MatPaginatorModule, MatProgressBarModule, MatSnackBarModule, MatTooltipModule, RouterLink],
	providers: [{ provide: MatPaginatorIntl, useFactory: createPaginatorIntl }],
	templateUrl: './boundaries.component.html',
	styleUrl: './boundaries.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BoundariesComponent implements OnInit {
	private readonly route = inject(ActivatedRoute);
	private readonly service = inject(BoundariesService);
	private readonly projectsService = inject(ProjectsService);
	private readonly countsService = inject(CountsService);
	private readonly dialog = inject(MatDialog);
	private readonly snackBar = inject(MatSnackBar);
	private readonly destroyRef = inject(DestroyRef);
	private projectRequest?: Subscription;
	private request?: Subscription;
	private requestedProjectId: string | null = null;
	readonly project = signal<Project | null>(null);
	readonly projectLoading = signal(true);
	readonly projectError = signal('');
	readonly boundaries = signal<Boundary[]>([]);
	readonly totalRecords = signal(0);
	readonly pageIndex = signal(0);
	readonly pageSize = signal(10);
	readonly searchTerm = signal('');
	readonly filter = signal('');
	readonly loading = signal(false);
	readonly error = signal(false);

	ngOnInit(): void {
		this.route.paramMap.pipe(
			map(params => params.get('projectId')),
			distinctUntilChanged(),
			takeUntilDestroyed(this.destroyRef),
		).subscribe((projectId) => {
			this.requestedProjectId = projectId;
			this.searchTerm.set('');
			this.filter.set('');
			this.loadProject();
		});
	}

	loadProject(): void {
		this.projectRequest?.unsubscribe();
		this.request?.unsubscribe();
		this.project.set(null);
		this.boundaries.set([]);
		this.totalRecords.set(0);
		this.pageIndex.set(0);
		this.loading.set(false);
		this.error.set(false);
		this.projectError.set('');
		this.projectLoading.set(true);
		const projectId = this.requestedProjectId;
		if (!projectId) {
			this.projectError.set($localize`:@@projectNotFound:This project no longer exists.`);
			this.projectLoading.set(false);
			return;
		}
		this.projectRequest = this.projectsService.get(projectId).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: (project) => {
				this.project.set(project);
				this.projectLoading.set(false);
				this.loadPage(0, this.pageSize());
			},
			error: (response: HttpErrorResponse) => {
				this.projectLoading.set(false);
				this.projectError.set(response.status === 404 || response.status === 400
					? $localize`:@@projectNotFound:This project no longer exists.`
					: $localize`:@@selectedProjectLoadError:Could not load the selected project. Please try again.`);
			},
		});
	}

	search(): void {
		const name = this.searchTerm().trim();
		this.searchTerm.set(name);
		this.filter.set(name);
		this.totalRecords.set(0);
		this.boundaries.set([]);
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

	editLabel(boundary: Boundary): string {
		return $localize`:@@editBoundaryNamed:Edit ${boundary.name}:name:`;
	}

	deleteLabel(boundary: Boundary): string {
		return $localize`:@@deleteBoundaryNamed:Delete ${boundary.name}:name:`;
	}

	openBoundaryForm(boundary: Boundary | null = null): void {
		const project = this.project();
		if (!project || (!boundary && !project.can_manage)) {
			return;
		}
		const dialog = this.dialog.open<BoundaryFormDialogComponent, BoundaryFormDialogData, boolean>(BoundaryFormDialogComponent, {
			data: { projectId: project.project, boundary },
			width: '480px',
			maxWidth: 'calc(100vw - 32px)',
		});
		dialog.afterClosed().pipe(takeUntilDestroyed(this.destroyRef)).subscribe((saved) => {
			if (saved && this.project()?.project === project.project) {
				const message = boundary
					? $localize`:@@boundaryUpdated:Boundary updated.`
					: $localize`:@@boundaryCreated:Boundary created.`;
				this.snackBar.open(message, undefined, { duration: 4000 });
				this.retry();
			}
		});
	}

	async openAdjustments(boundary: Boundary): Promise<void> {
		const project = this.project();
		if (!project) {
			return;
		}
		const count = await firstValueFrom(this.countsService.list(project.project, boundary.frontier)).then(counts => counts[0]).catch(() => undefined);
		if (!count) { this.snackBar.open($localize`:@@countLoadError:Could not load the counts.`, undefined, { duration: 4000 }); return; }
		const { AdjustmentsDialogComponent } = await import('./adjustments-dialog/adjustments-dialog.component');
		if (this.project()?.project !== project.project) {
			return;
		}
		const dialog = this.dialog.open(AdjustmentsDialogComponent, {
			data: { project, boundary, count },
			width: '820px',
			maxWidth: 'calc(100vw - 32px)',
		});
		dialog.afterClosed().pipe(takeUntilDestroyed(this.destroyRef)).subscribe(saved => {
			if (saved) {
				this.snackBar.open($localize`:@@adjustmentsSaved:Adjustment factors saved.`, undefined, { duration: 4000 });
			}
		});
	}

	async openCalculations(boundary?: Boundary): Promise<void> {
		const project = this.project();
		if (!project) return;
		const { CalculationsDialogComponent } = await import('../calculations/calculations-dialog.component');
		if (this.project()?.project !== project.project) return;
		this.dialog.open(CalculationsDialogComponent, { data: { project, boundary }, width: '960px', maxWidth: 'calc(100vw - 32px)' });
	}

	confirmDelete(boundary: Boundary): void {
		const project = this.project();
		if (!project?.can_manage) {
			return;
		}
		const dialog = this.dialog.open<BoundaryDeleteDialogComponent, BoundaryDeleteDialogData, boolean>(BoundaryDeleteDialogComponent, {
			data: { projectId: project.project, boundary },
			width: '440px',
			maxWidth: 'calc(100vw - 32px)',
		});
		dialog.afterClosed().pipe(takeUntilDestroyed(this.destroyRef)).subscribe((deleted) => {
			if (deleted && this.project()?.project === project.project) {
				this.snackBar.open($localize`:@@boundaryDeleted:Boundary deleted.`, undefined, { duration: 4000 });
				this.retry();
			}
		});
	}

	private loadPage(pageIndex: number, size: number): void {
		const project = this.project();
		if (!project) {
			return;
		}
		this.request?.unsubscribe();
		this.pageIndex.set(pageIndex);
		this.pageSize.set(size);
		this.loading.set(true);
		this.error.set(false);

		this.request = this.service.list(project.project, pageIndex + 1, size, this.filter()).pipe(
			takeUntilDestroyed(this.destroyRef),
		).subscribe({
			next: (result) => {
				const lastPageIndex = Math.max(0, Math.ceil(result.records / size) - 1);
				if (result.records > 0 && pageIndex > lastPageIndex) {
					this.loadPage(lastPageIndex, size);
					return;
				}
				this.boundaries.set(result.items);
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
