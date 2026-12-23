import { ChangeDetectionStrategy, Component, computed, DestroyRef, inject, OnInit, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { ActivatedRoute, RouterLink } from '@angular/router';
import { catchError, combineLatest, forkJoin, of, startWith, Subject, switchMap } from 'rxjs';
import { FUNCTION_TYPES, isDataFunction } from '../../services/functions.service';
import { filterProjectGraph, GraphNode, ProjectGraph, ProjectGraphService } from '../../services/project-graph.service';
import { Project, ProjectsService } from '../../services/projects.service';
import { layoutGraph, NODE_HEIGHT, NODE_WIDTH } from './graph-layout';

@Component({
	selector: 'app-project-graph',
	imports: [MatButtonModule, MatIconModule, MatProgressBarModule, RouterLink],
	templateUrl: './project-graph.component.html',
	styleUrl: './project-graph.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ProjectGraphComponent implements OnInit {
	private readonly route = inject(ActivatedRoute);
	private readonly service = inject(ProjectGraphService);
	private readonly projects = inject(ProjectsService);
	private readonly destroyRef = inject(DestroyRef);
	private readonly reload = new Subject<void>();
	readonly projectId = signal('');
	readonly project = signal<Project | null>(null);
	readonly graph = signal<ProjectGraph>({ groups: [], edges: [] });
	readonly loading = signal(false);
	readonly error = signal(false);
	readonly boundaryFilter = signal('');
	readonly selectedId = signal<string | null>(null);
	readonly zoom = signal(100);
	readonly visible = computed(() => filterProjectGraph(this.graph(), this.boundaryFilter()));
	readonly layout = computed(() => layoutGraph(this.visible()));
	readonly boundaries = computed(() => this.graph().groups.filter(group => group.id !== null));
	readonly selected = computed(() => this.graph().groups.flatMap(group => group.nodes).find(node => node.record.id === this.selectedId()) ?? null);
	readonly related = computed(() => {
		const id = this.selectedId();
		const neighbors = new Set(this.graph().edges.filter(edge => edge.source === id || edge.target === id)
			.map(edge => edge.source === id ? edge.target : edge.source));
		return this.graph().groups.flatMap(group => group.nodes).filter(node => neighbors.has(node.record.id));
	});
	readonly activeNodes = computed(() => new Set([this.selectedId(), ...this.related().map(node => node.record.id)]));
	readonly nodeWidth = NODE_WIDTH;
	readonly nodeHeight = NODE_HEIGHT;
	readonly isDataFunction = isDataFunction;

	ngOnInit(): void {
		combineLatest([this.route.paramMap, this.route.queryParamMap, this.reload.pipe(startWith(undefined))]).pipe(
			switchMap(([params, query]) => {
				const projectId = params.get('projectId') ?? '';
				this.projectId.set(projectId);
				this.boundaryFilter.set(query.get('boundary') ?? '');
				this.selectedId.set(null);
				this.project.set(null);
				this.graph.set({ groups: [], edges: [] });
				this.loading.set(true);
				this.error.set(false);
				return forkJoin({ project: this.projects.get(projectId), graph: this.service.load(projectId, query.get('boundary') ?? undefined, query.get('count') ?? undefined) })
					.pipe(catchError(() => of(null)));
			}),
			takeUntilDestroyed(this.destroyRef),
		).subscribe(result => {
			this.loading.set(false);
			if (!result) {
				this.error.set(true);
				return;
			}
			this.project.set(result.project);
			this.graph.set(result.graph);
			if (!this.boundaries().some(group => group.id === this.boundaryFilter())) this.boundaryFilter.set('');
		});
	}

	retry(): void { this.reload.next(); }

	setBoundary(id: string): void {
		this.boundaryFilter.set(id);
		this.selectedId.set(null);
	}

	selectNode(id: string): void {
		if (!this.visible().groups.some(group => group.nodes.some(node => node.record.id === id))) {
			this.boundaryFilter.set('');
		}
		this.selectedId.set(id);
	}

	changeZoom(delta: number): void {
		this.zoom.update(value => Math.max(50, Math.min(200, value + delta)));
	}

	typeLabel(node: GraphNode): string {
		return FUNCTION_TYPES.find(item => item.type === node.record.type)?.label ?? node.record.type;
	}

	boundaryName(node: GraphNode): string {
		return this.graph().groups.find(group => group.id === node.boundaryId)?.name ?? '';
	}

	shortLabel(value: string, max: number): string {
		return value.length > max ? value.slice(0, max - 1) + '…' : value;
	}
}
