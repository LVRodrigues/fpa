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
import { MatSelectModule } from '@angular/material/select';
import { MatSnackBar, MatSnackBarModule } from '@angular/material/snack-bar';
import { MatTooltipModule } from '@angular/material/tooltip';
import { ActivatedRoute, RouterLink } from '@angular/router';
import { distinctUntilChanged, forkJoin, map, Subscription } from 'rxjs';
import { Boundary, BoundariesService } from '../../services/boundaries.service';
import { FunctionRecord, FunctionsService, FunctionType, FUNCTION_TYPES, isDataFunction } from '../../services/functions.service';
import { complexityLabels, measureFunction } from '../../services/function-points';
import { Project, ProjectsService } from '../../services/projects.service';
import { createPaginatorIntl } from '../../services/paginator-intl';
import { FunctionFormDialogComponent, FunctionFormDialogData } from './function-form-dialog/function-form-dialog.component';
import { FunctionDeleteDialogComponent, FunctionDeleteDialogData } from './function-delete-dialog/function-delete-dialog.component';

@Component({
	selector: 'app-functions',
	imports: [MatButtonModule, MatDialogModule, MatFormFieldModule, MatIconModule, MatInputModule,
		MatPaginatorModule, MatProgressBarModule, MatSelectModule, MatSnackBarModule, MatTooltipModule, RouterLink],
	providers: [{ provide: MatPaginatorIntl, useFactory: createPaginatorIntl }],
	templateUrl: './functions.component.html',
	styleUrl: './functions.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FunctionsComponent implements OnInit {
	private readonly route = inject(ActivatedRoute);
	private readonly service = inject(FunctionsService);
	private readonly projectsService = inject(ProjectsService);
	private readonly boundariesService = inject(BoundariesService);
	private readonly dialog = inject(MatDialog);
	private readonly snackBar = inject(MatSnackBar);
	private readonly destroyRef = inject(DestroyRef);
	private contextRequest?: Subscription;
	private request?: Subscription;
	readonly projectId = signal<string | null>(null);
	private requestedBoundaryId: string | null = null;
	readonly project = signal<Project | null>(null);
	readonly boundary = signal<Boundary | null>(null);
	readonly contextLoading = signal(true);
	readonly contextError = signal('');
	readonly functions = signal<FunctionRecord[]>([]);
	readonly totalRecords = signal(0);
	readonly pageIndex = signal(0);
	readonly pageSize = signal(10);
	readonly searchTerm = signal('');
	readonly filter = signal('');
	readonly selectedType = signal<FunctionType | ''>('');
	readonly typeFilter = signal<FunctionType | ''>('');
	readonly loading = signal(false);
	readonly error = signal(false);
	readonly types = FUNCTION_TYPES;
	readonly complexityLabels = complexityLabels;
	readonly measure = measureFunction;

	ngOnInit(): void {
		this.route.paramMap.pipe(
			map(params => ({ projectId: params.get('projectId'), boundaryId: params.get('boundaryId') })),
			distinctUntilChanged((a, b) => a.projectId === b.projectId && a.boundaryId === b.boundaryId),
			takeUntilDestroyed(this.destroyRef),
		).subscribe(({ projectId, boundaryId }) => {
			this.projectId.set(projectId);
			this.requestedBoundaryId = boundaryId;
			this.searchTerm.set('');
			this.filter.set('');
			this.selectedType.set('');
			this.typeFilter.set('');
			this.loadContext();
		});
	}

	loadContext(): void {
		this.contextRequest?.unsubscribe();
		this.request?.unsubscribe();
		this.project.set(null);
		this.boundary.set(null);
		this.functions.set([]);
		this.totalRecords.set(0);
		this.pageIndex.set(0);
		this.loading.set(false);
		this.error.set(false);
		this.contextError.set('');
		this.contextLoading.set(true);
		const projectId = this.projectId();
		const boundaryId = this.requestedBoundaryId;
		if (!projectId || !boundaryId) {
			this.contextError.set($localize`:@@selectedBoundaryNotFound:This project or boundary no longer exists.`);
			this.contextLoading.set(false);
			return;
		}
		this.contextRequest = forkJoin({
			project: this.projectsService.get(projectId),
			boundary: this.boundariesService.get(projectId, boundaryId),
		}).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: ({ project, boundary }) => {
				this.project.set(project);
				this.boundary.set(boundary);
				this.contextLoading.set(false);
				this.loadPage(0, this.pageSize());
			},
			error: (response: HttpErrorResponse) => {
				this.contextLoading.set(false);
				this.contextError.set(response.status === 404 || response.status === 400
					? $localize`:@@selectedBoundaryNotFound:This project or boundary no longer exists.`
					: $localize`:@@selectedBoundaryLoadError:Could not load the selected boundary. Please try again.`);
			},
		});
	}

	search(): void {
		const name = this.searchTerm().trim();
		this.searchTerm.set(name);
		this.filter.set(name);
		this.typeFilter.set(this.selectedType());
		this.totalRecords.set(0);
		this.functions.set([]);
		this.loadPage(0, this.pageSize());
	}

	clearSearch(): void {
		this.searchTerm.set('');
		this.selectedType.set('');
		this.search();
	}

	changePage(event: PageEvent): void {
		this.loadPage(event.pageIndex, event.pageSize);
	}

	retry(): void {
		this.loadPage(this.pageIndex(), this.pageSize());
	}

	typeLabel(type: FunctionType): string {
		return this.types.find(option => option.type === type)?.label ?? type;
	}

	referenceSummary(record: FunctionRecord): string {
		if (isDataFunction(record)) {
			const records = record.rlrs.length;
			const elements = measureFunction(record).derCount ?? 0;
			return $localize`:@@dataFunctionReferenceSummary:${records}:records: RLR · ${elements}:elements: DER`;
		}
		return $localize`:@@transactionFunctionReferenceSummary:${record.alrs.length}:references: ALR`;
	}

	editLabel(record: FunctionRecord): string {
		return $localize`:@@editFunctionNamed:Edit ${record.name}:name:`;
	}

	deleteLabel(record: FunctionRecord): string {
		return $localize`:@@deleteFunctionNamed:Delete ${record.name}:name:`;
	}

	async openCalculations(): Promise<void> {
		const project = this.project();
		const boundary = this.boundary();
		if (!project || !boundary) return;
		const { CalculationsDialogComponent } = await import('../calculations/calculations-dialog.component');
		if (this.project()?.project !== project.project || this.boundary()?.frontier !== boundary.frontier) return;
		this.dialog.open(CalculationsDialogComponent, { data: { project, boundary }, width: '960px', maxWidth: 'calc(100vw - 32px)' });
	}

	openFunctionForm(record: FunctionRecord | null = null): void {
		const project = this.project();
		const boundary = this.boundary();
		if (!project || !boundary) {
			return;
		}
		const dialog = this.dialog.open<FunctionFormDialogComponent, FunctionFormDialogData, boolean>(FunctionFormDialogComponent, {
			data: { projectId: project.project, boundaryId: boundary.frontier, record },
			width: '780px',
			maxWidth: 'calc(100vw - 32px)',
		});
		dialog.afterClosed().pipe(takeUntilDestroyed(this.destroyRef)).subscribe(saved => {
			if (saved && this.project()?.project === project.project && this.boundary()?.frontier === boundary.frontier) {
				this.snackBar.open(record ? $localize`:@@functionUpdated:Function updated.` : $localize`:@@functionCreated:Function created.`, undefined, { duration: 4000 });
				this.retry();
			}
		});
	}

	confirmDelete(record: FunctionRecord): void {
		const project = this.project();
		const boundary = this.boundary();
		if (!project || !boundary) {
			return;
		}
		const dialog = this.dialog.open<FunctionDeleteDialogComponent, FunctionDeleteDialogData, boolean>(FunctionDeleteDialogComponent, {
			data: { projectId: project.project, boundaryId: boundary.frontier, record },
			width: '440px',
			maxWidth: 'calc(100vw - 32px)',
		});
		dialog.afterClosed().pipe(takeUntilDestroyed(this.destroyRef)).subscribe(deleted => {
			if (deleted && this.project()?.project === project.project && this.boundary()?.frontier === boundary.frontier) {
				this.snackBar.open($localize`:@@functionDeleted:Function deleted.`, undefined, { duration: 4000 });
				this.retry();
			}
		});
	}

	private loadPage(pageIndex: number, size: number): void {
		const project = this.project();
		const boundary = this.boundary();
		if (!project || !boundary) {
			return;
		}
		this.request?.unsubscribe();
		this.pageIndex.set(pageIndex);
		this.pageSize.set(size);
		this.loading.set(true);
		this.error.set(false);
		this.request = this.service.list(project.project, boundary.frontier, pageIndex + 1, size, this.filter(), this.typeFilter()).pipe(
			takeUntilDestroyed(this.destroyRef),
		).subscribe({
			next: result => {
				const lastPageIndex = Math.max(0, Math.ceil(result.records / size) - 1);
				if (result.records > 0 && pageIndex > lastPageIndex) {
					this.loadPage(lastPageIndex, size);
					return;
				}
				this.functions.set(result.items);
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
