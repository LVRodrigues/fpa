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
		http.expectOne(req => req.url === url + '/b/functions' && req.params.get('page') === '1').flush({ index: 1, pages: 2, items: [file] });
		http.expectOne(req => req.url === url + '/b/functions' && req.params.get('page') === '2').flush({ index: 2, pages: 2, items: [{ ALI: { ...file.ALI, id: 'g' } }] });
		http.expectOne(req => req.url === url + '/c/functions').flush({ index: 1, pages: 1, items: [file] });
		expect(result).toEqual([14, 7]);
		http.verify();
	});
});
