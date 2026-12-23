import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { environment } from '../../environments/environment';
import { CalculationsService } from './calculations.service';

describe('CalculationsService', () => {
	it('consolidates all boundary and function pages independently of list filters', () => {
		TestBed.configureTestingModule({ providers: [provideHttpClient(), provideHttpClientTesting()] });
		const http = TestBed.inject(HttpTestingController);
		const url = `${environment.apiBaseUrl}/projects/p/frontiers`;
		const boundary = { frontier: 'b', name: 'Boundary', description: null };
		const file = { ALI: { id: 'f', name: 'File', description: null, rlrs: [{ name: 'R', description: null, ders: [{ name: 'D', description: null }] }] } };
		let result: number[] = [];
		TestBed.inject(CalculationsService).project('p').subscribe(items => result = items.map(item => item.unadjusted!));
		http.expectOne(req => req.url === url && req.params.get('page') === '1').flush({ index: 1, pages: 2, items: [boundary] });
		http.expectOne(req => req.url === url && req.params.get('page') === '2').flush({ index: 2, pages: 2, items: [{ ...boundary, frontier: 'c' }] });
		const count = (frontier: string) => ({ count_id: frontier + '-count', frontier, name: 'Initial', stage: 'Stage', count_type: 'application', created_at: '2026-01-01T00:00:00Z', closed_at: null, use_adjustment_factors: false, use_empirical_factors: false });
		http.expectOne(url + '/b/counts').flush([count('b')]);
		http.expectOne(url + '/c/counts').flush([count('c')]);
		http.expectOne(req => req.url === url + '/b/functions' && req.params.get('page') === '1').flush({ index: 1, pages: 2, items: [file] });
		http.expectOne(req => req.url === url + '/b/functions' && req.params.get('page') === '2').flush({ index: 2, pages: 2, items: [{ ALI: { ...file.ALI, id: 'g' } }] });
		http.expectOne(req => req.url === url + '/c/functions').flush({ index: 1, pages: 1, items: [file] });
		expect(result).toEqual([14, 7]);
		http.verify();
	});
	it('consolidates at most one count per boundary of the same type and stage', () => {
		TestBed.configureTestingModule({ providers: [provideHttpClient(), provideHttpClientTesting()] });
		const http = TestBed.inject(HttpTestingController);
		const url = `${environment.apiBaseUrl}/projects/p/frontiers`;
		let result: string[] = [];
		TestBed.inject(CalculationsService).project('p').subscribe(items => result = items.map(item => item.count!.count_id));
		http.expectOne(req => req.url === url).flush({ index: 1, pages: 1, items: ['a', 'b', 'c'].map(frontier => ({ frontier, name: frontier, description: null })) });
		const count = (frontier: string, count_id: string, count_type: string, stage: string, created_at: string) => ({ frontier, count_id, count_type, stage, created_at, name: count_id, closed_at: null, use_adjustment_factors: false, use_empirical_factors: false });
		http.expectOne(url + '/a/counts').flush([count('a', 'a2', 'enhancement', 'R2', '2026-02-01'), count('a', 'a1', 'enhancement', 'R2', '2026-01-01')]);
		http.expectOne(url + '/b/counts').flush([count('b', 'b1', 'application', 'R2', '2026-01-01')]);
		http.expectOne(url + '/c/counts').flush([count('c', 'c1', 'enhancement', 'R2', '2026-01-01')]);
		http.expectOne(req => req.url === url + '/a/functions' && req.params.get('count') === 'a2').flush({ index: 1, pages: 0, items: [] });
		http.expectOne(req => req.url === url + '/c/functions' && req.params.get('count') === 'c1').flush({ index: 1, pages: 0, items: [] });
		expect(result).toEqual(['a2', 'c1']);
		http.verify();
	});

});
