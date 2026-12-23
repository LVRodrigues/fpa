import { HttpErrorResponse } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, computed, DestroyRef, inject, OnInit, signal } from '@angular/core';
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
import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { distinctUntilChanged, forkJoin, map, Subscription, switchMap } from 'rxjs';
import { Boundary, BoundariesService } from '../../services/boundaries.service';
import { countActionLabels, FunctionRecord, FunctionsService, FunctionType, FUNCTION_TYPES, isDataFunction } from '../../services/functions.service';
import { complexityLabels, measureFunction } from '../../services/function-points';
import { countTypeLabels, Project, ProjectsService } from '../../services/projects.service';
import { DatePipe } from '@angular/common';
import { CountsService, FrontierCount, countName, countStage, isApplicationBaseline } from '../../services/counts.service';
import { CountFormDialogComponent } from './count-form-dialog/count-form-dialog.component';
import { FinalizeCountDialogComponent } from './count-form-dialog/finalize-count-dialog.component';
import { createPaginatorIntl } from '../../services/paginator-intl';
import { FunctionFormDialogComponent, FunctionFormDialogData } from './function-form-dialog/function-form-dialog.component';
import { FunctionDeleteDialogComponent, FunctionDeleteDialogData } from './function-delete-dialog/function-delete-dialog.component';

@Component({
	selector: 'app-functions',
	imports: [MatButtonModule, MatDialogModule, MatFormFieldModule, MatIconModule, MatInputModule,
		MatPaginatorModule, MatProgressBarModule, MatSelectModule, MatSnackBarModule, MatTooltipModule, RouterLink, DatePipe],
	providers: [{ provide: MatPaginatorIntl, useFactory: createPaginatorIntl }],
	templateUrl: './functions.component.html',
	styleUrl: './functions.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FunctionsComponent implements OnInit {
	private readonly route = inject(ActivatedRoute);
	private readonly router = inject(Router);
	private readonly countsService = inject(CountsService);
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
	readonly counts = signal<FrontierCount[]>([]);
	readonly selectedCount = signal<FrontierCount | null>(null);
	readonly countName = countName;
	readonly countStage = countStage;
	readonly countTypeLabels = countTypeLabels;
	readonly countType = computed(() => this.selectedCount()?.count_type ?? 'application');
	readonly countClosed = computed(() => !!this.selectedCount()?.closed_at);
	readonly missingEnhancementBaseline = computed(() => {
		const count = this.selectedCount();
		return !!count && count.count_type === 'enhancement' && !count.closed_at &&
			!this.counts().some(source => source.count_id === count.source_count && isApplicationBaseline(source));
	});
	readonly countBusy = signal(false);
	readonly generatedApplication = computed(() => this.counts().find(item => item.generated_application && item.source_count === this.selectedCount()?.count_id));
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
	readonly countActionLabels = countActionLabels;
	readonly complexityLabels = complexityLabels;
	readonly measure = (record: FunctionRecord) => {
		const current = measureFunction(record);
		const saved = this.selectedCount()?.result?.functions.find(item => item.id === record.id);
		return saved ? { ...current, derCount: saved.derCount, referenceCount: saved.referenceCount, complexity: saved.complexity, points: saved.points } : current;
	};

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
		this.counts.set([]);
		this.selectedCount.set(null);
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
			counts: this.countsService.list(projectId, boundaryId),
		}).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: ({ project, boundary, counts }) => {
				this.project.set(project);
				this.boundary.set(boundary);
				this.counts.set(counts);
				this.selectedCount.set(counts.find(count => count.count_id === this.route.snapshot.queryParamMap.get('count')) ?? counts[0] ?? null);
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

	selectCount(id: string): void {
		const count = this.counts().find(item => item.count_id === id);
		if (!count || count.count_id === this.selectedCount()?.count_id) return;
		this.selectedCount.set(count);
		this.functions.set([]);
		this.totalRecords.set(0);
		void this.router.navigate([], { relativeTo: this.route, queryParams: { count: id }, queryParamsHandling: 'merge', replaceUrl: true });
		this.loadPage(0, this.pageSize());
	}

	openCountForm(count: FrontierCount | null = null): void {
		const project = this.project(); const boundary = this.boundary();
		if (!project || !boundary || count?.closed_at) return;
		this.dialog.open(CountFormDialogComponent, { data: { project: project.project, boundary, defaultType: project.count_type ?? 'application', count, counts: this.counts() }, width: '520px', maxWidth: 'calc(100vw - 32px)' }).afterClosed().pipe(takeUntilDestroyed(this.destroyRef)).subscribe(result => {
			if (!result || this.boundary()?.frontier !== boundary.frontier) return;
			const selected = this.selectedCount()?.count_id === result.count_id;
			this.counts.update(items => count ? items.map(item => item.count_id === result.count_id ? result : item) : [result, ...items]);
			if (selected) { this.selectedCount.set(result); this.retry(); } else this.selectCount(result.count_id);
		});
	}

	finalizeCount(): void {
		const project = this.project(); const boundary = this.boundary(); const count = this.selectedCount();
		if (!project || !boundary || !count || count.closed_at || this.countBusy() || this.missingEnhancementBaseline()) return;
		this.dialog.open(FinalizeCountDialogComponent, { width: '440px' }).afterClosed().pipe(takeUntilDestroyed(this.destroyRef)).subscribe(confirmed => {
			if (confirmed !== true || this.selectedCount()?.count_id !== count.count_id) return;
			this.countBusy.set(true);
			this.countsService.finalize(project.project, boundary.frontier, count.count_id).pipe(switchMap(() => this.countsService.list(project.project, boundary.frontier)), takeUntilDestroyed(this.destroyRef)).subscribe({
				next: items => this.refreshCountHistory(items, count.count_id),
				error: () => { this.countBusy.set(false); this.snackBar.open($localize`:@@countFinalizeError:Could not finalize the count.`, undefined, { duration: 4000 }); },
			});
		});
	}

	// Reconcile old finalized counts against their original baseline, retaining the original result for audit.
	reconcileCount(): void {
		const project = this.project(); const boundary = this.boundary(); const count = this.selectedCount();
		if (!project || !boundary || !count?.closed_at || !count.source_count || count.count_type !== 'enhancement' || count.reconciled_at || this.countBusy()) return;
		this.countBusy.set(true);
		this.countsService.reconcile(project.project, boundary.frontier, count.count_id).pipe(switchMap(() => this.countsService.list(project.project, boundary.frontier)), takeUntilDestroyed(this.destroyRef)).subscribe({
			next: items => this.refreshCountHistory(items, count.count_id),
			error: () => { this.countBusy.set(false); this.snackBar.open($localize`:@@countReconcileError:Could not reconcile the count with its baseline.`, undefined, { duration: 4000 }); },
		});
	}

	private refreshCountHistory(items: FrontierCount[], countId: string): void {
		this.countBusy.set(false);
		if (this.selectedCount()?.count_id !== countId) return;
		this.counts.set(items);
		this.selectedCount.set(items.find(item => item.count_id === countId) ?? null);
		this.retry();
	}

	openApplication(): void {
		const project = this.project(); const boundary = this.boundary(); const count = this.selectedCount();
		if (!project || !boundary || !count?.closed_at || count.count_type === 'application' || this.countBusy()) return;
		const generated = this.generatedApplication();
		if (generated) { this.selectCount(generated.count_id); return; }
		this.countBusy.set(true);
		this.countsService.application(project.project, boundary.frontier, count.count_id).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: result => {
				this.countBusy.set(false);
				if (this.selectedCount()?.count_id !== count.count_id) return;
				this.counts.update(items => items.some(item => item.count_id === result.count_id) ? items : [result, ...items]);
				this.selectCount(result.count_id);
			},
			error: () => {
				this.countBusy.set(false);
				this.snackBar.open($localize`:@@generateApplicationError:Could not generate the application baseline.`, undefined, { duration: 4000 });
			},
		});
	}

	async openCountAdjustments(): Promise<void> {
		const project = this.project(); const boundary = this.boundary(); const count = this.selectedCount();
		if (!project || !boundary || !count) return;
		const { AdjustmentsDialogComponent } = await import('../boundaries/adjustments-dialog/adjustments-dialog.component');
		if (this.selectedCount()?.count_id !== count.count_id) return;
		this.dialog.open(AdjustmentsDialogComponent, { data: { project, boundary, count }, width: '820px', maxWidth: 'calc(100vw - 32px)' });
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

	isBaselineDeletion(record: FunctionRecord): boolean {
		return record.count_action === 'deleted' && this.countType() === 'enhancement' && !!this.selectedCount()?.source_count;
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
		const count = this.selectedCount();
		if (!project || !boundary || !count) return;
		const { CalculationsDialogComponent } = await import('../calculations/calculations-dialog.component');
		if (this.project()?.project !== project.project || this.boundary()?.frontier !== boundary.frontier) return;
		this.dialog.open(CalculationsDialogComponent, { data: { project, boundary, count }, width: '960px', maxWidth: 'calc(100vw - 32px)' });
	}

	openFunctionForm(record: FunctionRecord | null = null): void {
		const project = this.project();
		const boundary = this.boundary();
		const count = this.selectedCount();
		if (!project || !boundary || !count || count.closed_at || this.countBusy() || (record && this.isBaselineDeletion(record))) {
			return;
		}
		const dialog = this.dialog.open<FunctionFormDialogComponent, FunctionFormDialogData, boolean>(FunctionFormDialogComponent, {
			data: { projectId: project.project, boundaryId: boundary.frontier, record, countType: count.count_type, countId: count.count_id, sourceCount: count.source_count },
			width: '780px',
			maxWidth: 'calc(100vw - 32px)',
		});
		dialog.afterClosed().pipe(takeUntilDestroyed(this.destroyRef)).subscribe(saved => {
			if (saved && this.project()?.project === project.project && this.boundary()?.frontier === boundary.frontier && this.selectedCount()?.count_id === count.count_id) {
				this.snackBar.open(record ? $localize`:@@functionUpdated:Function updated.` : $localize`:@@functionCreated:Function created.`, undefined, { duration: 4000 });
				this.retry();
			}
		});
	}

	confirmDelete(record: FunctionRecord): void {
		const project = this.project();
		const boundary = this.boundary();
		const count = this.selectedCount();
		if (!project || !boundary || !count || count.closed_at || this.countBusy() || this.isBaselineDeletion(record)) {
			return;
		}
		const dialog = this.dialog.open<FunctionDeleteDialogComponent, FunctionDeleteDialogData, boolean>(FunctionDeleteDialogComponent, {
			data: { projectId: project.project, boundaryId: boundary.frontier, record, countId: count.count_id, baselineRemoval: count.count_type === 'enhancement' && !!count.source_count && !!record.baseline_function_id },
			width: '440px',
			maxWidth: 'calc(100vw - 32px)',
		});
		dialog.afterClosed().pipe(takeUntilDestroyed(this.destroyRef)).subscribe(deleted => {
			if (deleted && this.project()?.project === project.project && this.boundary()?.frontier === boundary.frontier && this.selectedCount()?.count_id === count.count_id) {
				this.snackBar.open($localize`:@@functionDeleted:Function deleted.`, undefined, { duration: 4000 });
				this.retry();
			}
		});
	}

	private loadPage(pageIndex: number, size: number): void {
		const project = this.project();
		const boundary = this.boundary();
		const count = this.selectedCount();
		if (!project || !boundary || !count) {
			return;
		}
		this.request?.unsubscribe();
		this.pageIndex.set(pageIndex);
		this.pageSize.set(size);
		this.loading.set(true);
		this.error.set(false);
		this.request = this.service.list(project.project, boundary.frontier, pageIndex + 1, size, this.filter(), this.typeFilter(), count.count_id).pipe(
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
