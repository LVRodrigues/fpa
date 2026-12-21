import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { environment } from '../../environments/environment';
import { DataFunction, FunctionInput, FunctionRecord, FunctionsService } from './functions.service';

const url = `${environment.apiBaseUrl}/projects/project-a/frontiers/boundary-a/functions`;
const dataBody = { id: 'data-a', name: 'Inventory', description: null, rlrs: [{ name: 'Record', description: null, ders: [{ name: 'Field', description: null }] }] };
const transactionBody = { id: 'transaction-a', name: 'Register', description: null, alrs: [{ ALI: dataBody }] };

describe('FunctionsService', () => {
	let service: FunctionsService;
	let http: HttpTestingController;

	beforeEach(() => {
		TestBed.configureTestingModule({ providers: [provideHttpClient(), provideHttpClientTesting()] });
		service = TestBed.inject(FunctionsService);
		http = TestBed.inject(HttpTestingController);
	});

	afterEach(() => http.verify());

	it('decodes all five tagged function types and their references', () => {
		let items: FunctionRecord[] = [];
		service.list('project-a', 'boundary-a', 1, 10, 'Inventory', 'ALI').subscribe(page => items = page.items);
		const request = http.expectOne(req => req.url === url);
		expect(request.request.params.get('name')).toBe('Inventory');
		expect(request.request.params.get('type')).toBe('ALI');
		request.flush({ pages: 1, index: 1, size: 5, records: 5, items: [{ ALI: dataBody }, { AIE: dataBody }, { EE: transactionBody }, { CE: transactionBody }, { SE: transactionBody }] });
		expect(items.map(item => item.type)).toEqual(['ALI', 'AIE', 'EE', 'CE', 'SE']);
		expect(items[0]).toEqual({ ...dataBody, type: 'ALI' });
		expect(items[2]).toEqual({ ...transactionBody, type: 'EE', alrs: [{ ...dataBody, type: 'ALI' }] });
	});

	it('sends tagged data and transaction payloads without UI-only fields', () => {
		for (const type of ['ALI', 'AIE', 'EE', 'CE', 'SE'] as const) {
			const isData = type === 'ALI' || type === 'AIE';
			const input: FunctionInput = isData
				? { type, name: 'Test', description: null, rlrs: dataBody.rlrs }
				: { type, name: 'Test', description: null, alrs: [{ id: 'data-a' }] };
			const { type: _, ...body } = input;
			service.create('project-a', 'boundary-a', input).subscribe();
			const create = http.expectOne(url);
			expect(create.request.method).toBe('POST');
			expect(create.request.body).toEqual({ [type]: body });
			create.flush({ [type]: isData ? dataBody : transactionBody });
			service.update('project-a', 'boundary-a', 'id-a', input).subscribe();
			const update = http.expectOne(`${url}/id-a`);
			expect(update.request.method).toBe('PUT');
			expect(update.request.body).toEqual({ [type]: body });
			update.flush({ [type]: isData ? dataBody : transactionBody });
		}
	});

	it('loads every page of ALI and AIE options', () => {
		let result: DataFunction[] = [];
		service.dataFunctions('project-a', 'boundary-a').subscribe(items => result = items);
		const ali = http.expectOne(req => req.url === url && req.params.get('type') === 'ALI');
		const aie = http.expectOne(req => req.url === url && req.params.get('type') === 'AIE');
		expect(ali.request.params.get('size')).toBe('50');
		ali.flush({ pages: 2, index: 1, size: 1, records: 51, items: [{ ALI: dataBody }] });
		const next = http.expectOne(req => req.url === url && req.params.get('type') === 'ALI' && req.params.get('page') === '2');
		next.flush({ pages: 2, index: 2, size: 1, records: 51, items: [{ ALI: { ...dataBody, id: 'data-b' } }] });
		aie.flush({ pages: 1, index: 1, size: 1, records: 1, items: [{ AIE: { ...dataBody, id: 'data-c' } }] });
		expect(result.map(item => item.id)).toEqual(['data-a', 'data-b', 'data-c']);
	});
});
