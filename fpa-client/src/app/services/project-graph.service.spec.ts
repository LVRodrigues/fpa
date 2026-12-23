import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { environment } from '../../environments/environment';
import { DataFunction, TransactionFunction } from './functions.service';
import { buildProjectGraph, filterProjectGraph, ProjectGraphService } from './project-graph.service';
import { layoutGraph } from '../components/project-graph/graph-layout';

const first = { frontier: 'a', name: 'Sales', description: null };
const second = { frontier: 'b', name: 'Billing', description: null };
const file: DataFunction = { id: 'file', type: 'ALI', name: 'Customer', description: null, rlrs: [] };
const other: DataFunction = { id: 'other', type: 'AIE', name: 'Rates', description: null, rlrs: [] };
const external: DataFunction = { id: 'external', type: 'ALI', name: 'Outside', description: null, rlrs: [] };
const transaction: TransactionFunction = { id: 'transaction', type: 'EE', name: 'Register', description: null, alrs: [file, other, other, external] };
const incoming: TransactionFunction = { id: 'incoming', type: 'CE', name: 'Consult', description: null, alrs: [file] };
const unconnected: DataFunction = { id: 'unconnected', type: 'ALI', name: 'Isolated', description: null, rlrs: [] };

describe('Project relationship graph', () => {
	it('groups every function by actual boundary and includes distinct cross-boundary and external references', () => {
		const graph = buildProjectGraph([
			{ boundary: first, functions: [file, transaction] },
			{ boundary: second, functions: [other, incoming, unconnected] },
		]);
		expect(graph.groups.map(group => group.id)).toEqual(['a', 'b', null]);
		expect(graph.groups[2].nodes.map(node => node.record.id)).toEqual(['external']);
		expect(graph.edges).toEqual([
			{ source: 'transaction', target: 'file' },
			{ source: 'transaction', target: 'other' },
			{ source: 'transaction', target: 'external' },
			{ source: 'incoming', target: 'file' },
		]);
		const drawing = layoutGraph(graph);
		expect(drawing.edges.map(edge => edge.crossBoundary)).toEqual([false, true, true, true]);
		expect(drawing.groups[1].y).toBeGreaterThan(drawing.groups[0].y + drawing.groups[0].height);
	});

	it('filters a boundary with all directly connected functions in other boundaries without inventing relations', () => {
		const graph = buildProjectGraph([
			{ boundary: first, functions: [file, transaction] },
			{ boundary: second, functions: [other, incoming, unconnected] },
		]);
		const filtered = filterProjectGraph(graph, 'a');
		expect(filtered.groups.map(group => group.nodes.map(node => node.record.id))).toEqual([
			['file', 'transaction'], ['other', 'incoming'], ['external'],
		]);
		expect(filtered.edges.length).toBe(4);
		expect(filterProjectGraph(graph, '')).toBe(graph);
	});

	it('preserves empty boundaries and an empty project', () => {
		expect(layoutGraph(buildProjectGraph([])).groups).toEqual([]);
		const empty = buildProjectGraph([{ boundary: first, functions: [] }]);
		expect(filterProjectGraph(empty, 'a').groups[0].nodes).toEqual([]);
		expect(layoutGraph(empty).groups[0].height).toBeGreaterThan(0);
	});

	it('loads every boundary and function page without depending on the list filters', () => {
		TestBed.configureTestingModule({ providers: [provideHttpClient(), provideHttpClientTesting()] });
		const http = TestBed.inject(HttpTestingController);
		const url = `${environment.apiBaseUrl}/projects/p/frontiers`;
		const wire = { ALI: { id: 'file', name: 'Customer', description: null, rlrs: [] } };
		let result: ReturnType<typeof buildProjectGraph> | undefined;
		TestBed.inject(ProjectGraphService).load('p').subscribe(graph => result = graph);
		http.expectOne(req => req.url === url && req.params.get('page') === '1').flush({ index: 1, pages: 2, items: [first] });
		http.expectOne(req => req.url === url && req.params.get('page') === '2').flush({ index: 2, pages: 2, items: [second] });
		const count = (frontier: string) => ({ count_id: frontier + '-count', frontier, name: 'Initial', stage: 'Stage', count_type: 'application', created_at: '2026-01-01T00:00:00Z', closed_at: null, use_adjustment_factors: false, use_empirical_factors: false });
		http.expectOne(url + '/a/counts').flush([count('a')]);
		http.expectOne(url + '/b/counts').flush([count('b')]);
		http.expectOne(req => req.url === url + '/a/functions' && req.params.get('page') === '1').flush({ index: 1, pages: 2, items: [wire] });
		http.expectOne(req => req.url === url + '/a/functions' && req.params.get('page') === '2').flush({ index: 2, pages: 2, items: [{ ALI: { ...wire.ALI, id: 'other' } }] });
		http.expectOne(req => req.url === url + '/b/functions').flush({ index: 1, pages: 0, items: [] });
		expect(result?.groups.map(group => group.nodes.length)).toEqual([2, 0]);
		http.verify();
	});
});
