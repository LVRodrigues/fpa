import { inject, Injectable } from '@angular/core';
import { concatMap, from, map, toArray } from 'rxjs';
import { Boundary } from './boundaries.service';
import { CountsService, countName } from './counts.service';
import { FunctionRecord, FunctionsService, isDataFunction } from './functions.service';

export interface BoundaryFunctions {
	boundary: Boundary;
	functions: FunctionRecord[];
}

export interface GraphNode {
	record: FunctionRecord;
	boundaryId: string | null;
}

export interface GraphEdge {
	source: string;
	target: string;
}

export interface GraphGroup {
	id: string | null;
	name: string;
	nodes: GraphNode[];
}

export interface ProjectGraph {
	groups: GraphGroup[];
	edges: GraphEdge[];
}

export function buildProjectGraph(boundaries: BoundaryFunctions[]): ProjectGraph {
	const groups: GraphGroup[] = boundaries.map(({ boundary, functions }) => ({
		id: boundary.frontier, name: boundary.name,
		nodes: functions.map(record => ({ record, boundaryId: boundary.frontier })),
	}));
	const nodes = new Map(groups.flatMap(group => group.nodes.map(node => [node.record.id, node] as const)));
	const external = new Map<string, GraphNode>();
	const edges: GraphEdge[] = [];
	for (const group of groups) {
		for (const node of group.nodes) {
			if (isDataFunction(node.record)) continue;
			for (const reference of new Map(node.record.alrs.map(record => [record.id, record])).values()) {
				if (!nodes.has(reference.id)) {
					external.set(reference.id, { record: reference, boundaryId: null });
				}
				edges.push({ source: node.record.id, target: reference.id });
			}
		}
	}
	if (external.size) {
		groups.push({ id: null, name: $localize`:@@graphExternalData:Referenced data outside the project`, nodes: [...external.values()] });
	}
	return { groups, edges };
}

export function filterProjectGraph(graph: ProjectGraph, boundaryId: string): ProjectGraph {
	if (!boundaryId) return graph;
	const selected = new Set(graph.groups.find(group => group.id === boundaryId)?.nodes.map(node => node.record.id) ?? []);
	const edges = graph.edges.filter(edge => selected.has(edge.source) || selected.has(edge.target));
	const visible = new Set([...selected, ...edges.flatMap(edge => [edge.source, edge.target])]);
	const groups = graph.groups.map(group => ({ ...group, nodes: group.nodes.filter(node => visible.has(node.record.id)) }))
		.filter(group => group.id === boundaryId || group.nodes.length > 0);
	return { groups, edges };
}

@Injectable({ providedIn: 'root' })
export class ProjectGraphService {
	private readonly counts = inject(CountsService);
	private readonly functions = inject(FunctionsService);

	load(projectId: string, boundaryId?: string, countId?: string) {
		return this.counts.project(projectId).pipe(
			concatMap(sets => {
				const selected = sets.find(set => set.boundary.frontier === boundaryId)?.counts.find(count => count.count_id === countId);
				const scoped = sets.flatMap(set => {
					const count = set.boundary.frontier === boundaryId && selected ? selected : selected
						? set.counts.find(count => count.count_type === selected.count_type && count.stage.trim().toLowerCase() === selected.stage.trim().toLowerCase())
						: set.counts[0];
					return count ? [{ boundary: { ...set.boundary, name: `${set.boundary.name} · ${countName(count)}` }, count }] : [];
				});
				return from(scoped).pipe(concatMap(({ boundary, count }) => this.functions.all(projectId, boundary.frontier, '', count.count_id).pipe(map(functions => ({ boundary, functions })))), toArray());
			}), map(buildProjectGraph),
		);
	}
}
