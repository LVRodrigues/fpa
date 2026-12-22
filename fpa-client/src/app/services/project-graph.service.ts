import { inject, Injectable } from '@angular/core';
import { concatMap, from, map, toArray } from 'rxjs';
import { Boundary, BoundariesService } from './boundaries.service';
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
	private readonly boundaries = inject(BoundariesService);
	private readonly functions = inject(FunctionsService);

	load(projectId: string) {
		return this.boundaries.all(projectId).pipe(
			concatMap(boundaries => from(boundaries).pipe(
				concatMap(boundary => this.functions.all(projectId, boundary.frontier).pipe(map(functions => ({ boundary, functions })))),
				toArray(),
			)),
			map(buildProjectGraph),
		);
	}
}
