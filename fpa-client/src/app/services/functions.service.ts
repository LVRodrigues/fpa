import { HttpClient, HttpParams } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { EMPTY, expand, forkJoin, map, reduce } from 'rxjs';
import { environment } from '../../environments/environment';
import { Page } from './page';

export type DataFunctionType = 'ALI' | 'AIE';
export type TransactionFunctionType = 'EE' | 'CE' | 'SE';
export type FunctionType = DataFunctionType | TransactionFunctionType;

export interface DataElement {
	name: string;
	description: string | null;
}

export interface LogicalRecord extends DataElement {
	ders: DataElement[];
}

interface FunctionFields extends DataElement {
	id: string;
}

interface DataFunctionBody extends FunctionFields {
	rlrs: LogicalRecord[];
}

type DataFunctionWire = { ALI: DataFunctionBody } | { AIE: DataFunctionBody };

export interface ReferencedDER {
	function: string;
	rlr: string;
	name: string;
}

export interface TransactionDERs {
	selected: ReferencedDER[];
	specific: DataElement[];
}

interface TransactionFunctionBody extends FunctionFields {
	der_count?: number | null;
	der_details?: TransactionDERs | null;
	alrs: DataFunctionWire[];
}

type FunctionWire = DataFunctionWire | { EE: TransactionFunctionBody } | { CE: TransactionFunctionBody } | { SE: TransactionFunctionBody };

export interface DataFunction extends DataFunctionBody {
	type: DataFunctionType;
}

export interface TransactionFunction extends FunctionFields {
	type: TransactionFunctionType;
	der_count?: number | null;
	der_details?: TransactionDERs | null;
	alrs: DataFunction[];
}

export type FunctionRecord = DataFunction | TransactionFunction;

export type FunctionInput = (DataElement & { type: DataFunctionType; rlrs: LogicalRecord[] })
	| (DataElement & { type: TransactionFunctionType; der_count?: number | null; der_details?: TransactionDERs; alrs: { id: string }[] });

export const FUNCTION_TYPES: { type: FunctionType; label: string }[] = [
	{ type: 'ALI', label: $localize`:@@functionALI:Internal Logical File` },
	{ type: 'AIE', label: $localize`:@@functionAIE:External Interface File` },
	{ type: 'EE', label: $localize`:@@functionEE:External Input` },
	{ type: 'CE', label: $localize`:@@functionCE:External Inquiry` },
	{ type: 'SE', label: $localize`:@@functionSE:External Output` },
];

export function isDataFunction(record: FunctionRecord): record is DataFunction {
	return record.type === 'ALI' || record.type === 'AIE';
}

function decodeDataFunction(wire: DataFunctionWire): DataFunction {
	return 'ALI' in wire ? { ...wire.ALI, type: 'ALI' } : { ...wire.AIE, type: 'AIE' };
}

function decodeFunction(wire: FunctionWire): FunctionRecord {
	if ('ALI' in wire || 'AIE' in wire) {
		return decodeDataFunction(wire);
	}
	if ('EE' in wire) {
		return { ...wire.EE, type: 'EE', alrs: wire.EE.alrs.map(decodeDataFunction) };
	}
	if ('CE' in wire) {
		return { ...wire.CE, type: 'CE', alrs: wire.CE.alrs.map(decodeDataFunction) };
	}
	return { ...wire.SE, type: 'SE', alrs: wire.SE.alrs.map(decodeDataFunction) };
}

@Injectable({ providedIn: 'root' })
export class FunctionsService {
	private readonly http = inject(HttpClient);
	private readonly projectsUrl = `${environment.apiBaseUrl}/projects`;

	private url(projectId: string, boundaryId: string): string {
		return `${this.projectsUrl}/${encodeURIComponent(projectId)}/frontiers/${encodeURIComponent(boundaryId)}/functions`;
	}

	list(projectId: string, boundaryId: string, page: number, size: number, name = '', type: FunctionType | '' = '') {
		let params = new HttpParams().set('page', page).set('size', size);
		if (name) {
			params = params.set('name', name);
		}
		if (type) {
			params = params.set('type', type);
		}
		return this.http.get<Page<FunctionWire>>(this.url(projectId, boundaryId), { params }).pipe(
			map(result => ({ ...result, items: result.items.map(decodeFunction) })),
		);
	}

	all(projectId: string, boundaryId: string, type: FunctionType | '' = '') {
		return this.list(projectId, boundaryId, 1, 50, '', type).pipe(
			expand(page => page.index < page.pages
				? this.list(projectId, boundaryId, page.index + 1, 50, '', type)
				: EMPTY),
			reduce((items, page) => items.concat(page.items), [] as FunctionRecord[]),
		);
	}

	dataFunctions(projectId: string, boundaryId: string) {
		return forkJoin([this.all(projectId, boundaryId, 'ALI'), this.all(projectId, boundaryId, 'AIE')])
			.pipe(map(([ali, aie]) => [...ali, ...aie].filter(isDataFunction)));
	}

	create(projectId: string, boundaryId: string, input: FunctionInput) {
		const { type, ...body } = input;
		return this.http.post<FunctionWire>(this.url(projectId, boundaryId), { [type]: body }).pipe(map(decodeFunction));
	}

	update(projectId: string, boundaryId: string, id: string, input: FunctionInput) {
		const { type, ...body } = input;
		return this.http.put<FunctionWire>(`${this.url(projectId, boundaryId)}/${encodeURIComponent(id)}`, { [type]: body }).pipe(map(decodeFunction));
	}

	remove(projectId: string, boundaryId: string, id: string) {
		return this.http.delete<void>(`${this.url(projectId, boundaryId)}/${encodeURIComponent(id)}`);
	}
}
