import { DatePipe, DecimalPipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, DestroyRef, inject, LOCALE_ID, OnInit, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { ActivatedRoute, RouterLink } from '@angular/router';
import { catchError, combineLatest, forkJoin, of, startWith, Subject, switchMap } from 'rxjs';
import { Boundary, BoundariesService } from '../../services/boundaries.service';
import { countName, countStage, CountsService, FrontierCount } from '../../services/counts.service';
import { countBreakdownLabels } from '../../services/function-points';
import { countTypeLabels, Project, ProjectsService } from '../../services/projects.service';
import { HistoryPoint, layoutHistory } from './history-layout';

@Component({
	selector: 'app-count-history',
	imports: [DatePipe, DecimalPipe, MatButtonModule, MatIconModule, MatProgressBarModule, RouterLink],
	templateUrl: './count-history.component.html',
	styleUrl: './count-history.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CountHistoryComponent implements OnInit {
	private readonly route = inject(ActivatedRoute);
	private readonly projects = inject(ProjectsService);
	private readonly boundaries = inject(BoundariesService);
	private readonly countsService = inject(CountsService);
	private readonly destroyRef = inject(DestroyRef);
	private readonly reload = new Subject<void>();
	private readonly signedNumber = new Intl.NumberFormat(inject(LOCALE_ID), { signDisplay: 'exceptZero', maximumFractionDigits: 0 });
	readonly projectId = signal('');
	readonly boundaryId = signal('');
	readonly project = signal<Project | null>(null);
	readonly boundary = signal<Boundary | null>(null);
	readonly counts = signal<FrontierCount[]>([]);
	readonly loading = signal(true);
	readonly error = signal(false);
	readonly selectedId = signal<string | null>(null);
	readonly layout = computed(() => layoutHistory(this.counts()));
	readonly latestBaseline = computed(() => this.layout().points.filter(point => point.count.count_type === 'application').at(-1));
	readonly latestEnhancement = computed(() => this.layout().points.filter(point => point.count.count_type === 'enhancement').at(-1));
	readonly selected = computed(() => this.layout().points.find(point => point.count.count_id === this.selectedId()) ?? null);
	readonly selectedSource = computed(() => this.layout().points.find(point => point.count.count_id === this.selected()?.count.source_count));
	readonly countName = countName;
	readonly countStage = countStage;
	readonly countTypeLabels = countTypeLabels;
	readonly countBreakdownLabels = countBreakdownLabels;
	readonly enhancementActions = ['added', 'changed', 'deleted', 'conversion'] as const;
	readonly pointUnit = $localize`:@@historyPointUnit:FP`;

	ngOnInit(): void {
		combineLatest([this.route.paramMap, this.reload.pipe(startWith(undefined))]).pipe(
			switchMap(([params]) => {
				const project = params.get('projectId') ?? '';
				const boundary = params.get('boundaryId') ?? '';
				this.projectId.set(project);
				this.boundaryId.set(boundary);
				this.project.set(null);
				this.boundary.set(null);
				this.counts.set([]);
				this.selectedId.set(null);
				this.loading.set(true);
				this.error.set(false);
				return forkJoin({
					project: this.projects.get(project),
					boundary: this.boundaries.get(project, boundary),
					counts: this.countsService.list(project, boundary),
				}).pipe(catchError(() => of(null)));
			}),
			takeUntilDestroyed(this.destroyRef),
		).subscribe(result => {
			this.loading.set(false);
			if (!result) {
				this.error.set(true);
				return;
			}
			this.project.set(result.project);
			this.boundary.set(result.boundary);
			this.counts.set(result.counts.filter(count => count.frontier === result.boundary.frontier));
			this.selectedId.set(this.layout().points.at(-1)?.count.count_id ?? null);
		});
	}

	retry(): void { this.reload.next(); }

	select(point: HistoryPoint): void { this.selectedId.set(point.count.count_id); }

	variation(value: number | null): string {
		return value === null ? '—' : this.signedNumber.format(value);
	}

	sourceName(count: FrontierCount): string {
		const source = this.counts().find(item => item.count_id === count.source_count);
		return source ? countName(source) : '—';
	}

	shortName(count: FrontierCount): string {
		const source = count.generated_application ? this.counts().find(item => item.count_id === count.source_count) : undefined;
		const name = countName(source ?? count);
		return name.length > 22 ? name.slice(0, 21) + '…' : name;
	}

	pointLabel(point: HistoryPoint): string {
		return `${countTypeLabels[point.count.count_type]} · ${countName(point.count)} · ${point.applicationPoints ?? '—'} ${this.pointUnit}`;
	}
}
