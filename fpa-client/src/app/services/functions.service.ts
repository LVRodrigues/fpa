import { HttpClient, HttpParams } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { EMPTY, expand, forkJoin, map, reduce } from 'rxjs';
import { environment } from '../../environments/environment';
import { Page } from './page';
import type { CountType } from './projects.service';

export type DataFunctionType = 'ALI' | 'AIE';
export type TransactionFunctionType = 'EE' | 'CE' | 'SE';
export type FunctionType = DataFunctionType | TransactionFunctionType;

export type CountAction = 'regular' | 'added' | 'changed' | 'deleted' | 'conversion';
export const countActionLabels: Record<CountAction, string> = {
	regular: $localize`:@@actionRegular:Existing function`,
	added: $localize`:@@actionAdded:Added`,
	changed: $localize`:@@actionChanged:Changed`,
	deleted: $localize`:@@actionDeleted:Deleted`,
	conversion: $localize`:@@actionConversion:Conversion`,
};
export function allowedCountActions(type: CountType): CountAction[] {
	if (type === 'application') return ['regular'];
	if (type === 'development') return ['regular', 'added', 'conversion'];
	return ['regular', 'added', 'changed', 'deleted', 'conversion'];
}
interface CountScope {
	count_action?: CountAction;
	previous_points?: number | null;
}

export interface DataElement {
	name: string;
	description: string | null;
	logical_key?: string;
}

export interface LogicalRecord extends DataElement {
	ders: DataElement[];
}

interface FunctionFields extends DataElement, CountScope {
	id: string;
	baseline_function_id?: string | null;
}

interface DataFunctionBody extends FunctionFields {
	rlrs: LogicalRecord[];
}

type DataFunctionWire = { ALI: DataFunctionBody } | { AIE: DataFunctionBody };

export interface ReferencedDER {
	logical_key?: string;
	function: string;
	rlr: string;
	name: string;
}

export function logicalDerKey(element: { name: string; logical_key?: string }): string {
	return (element.logical_key?.trim() || element.name.trim()).toLowerCase();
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

export type FunctionInput = CountScope & ((DataElement & { type: DataFunctionType; rlrs: LogicalRecord[] })
	| (DataElement & { type: TransactionFunctionType; der_count?: number | null; der_details?: TransactionDERs; alrs: { id: string }[] }));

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

	list(projectId: string, boundaryId: string, page: number, size: number, name = '', type: FunctionType | '' = '', count?: string) {
		let params = new HttpParams().set('page', page).set('size', size);
		if (count) params = params.set('count', count);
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

	all(projectId: string, boundaryId: string, type: FunctionType | '' = '', count?: string) {
		return this.list(projectId, boundaryId, 1, 50, '', type, count).pipe(
			expand(page => page.index < page.pages
				? this.list(projectId, boundaryId, page.index + 1, 50, '', type, count)
				: EMPTY),
			reduce((items, page) => items.concat(page.items), [] as FunctionRecord[]),
		);
	}

	dataFunctions(projectId: string, boundaryId: string, count?: string) {
		return forkJoin([this.all(projectId, boundaryId, 'ALI', count), this.all(projectId, boundaryId, 'AIE', count)])
			.pipe(map(([ali, aie]) => [...ali, ...aie].filter(isDataFunction).filter(record => record.count_action !== 'deleted')));
	}

	create(projectId: string, boundaryId: string, input: FunctionInput, count?: string) {
		const { type, ...body } = input;
		return this.http.post<FunctionWire>(this.url(projectId, boundaryId), { [type]: body }, { params: count ? { count } : {} }).pipe(map(decodeFunction));
	}

	update(projectId: string, boundaryId: string, id: string, input: FunctionInput, count?: string) {
		const { type, ...body } = input;
		return this.http.put<FunctionWire>(`${this.url(projectId, boundaryId)}/${encodeURIComponent(id)}`, { [type]: body }, { params: count ? { count } : {} }).pipe(map(decodeFunction));
	}

	remove(projectId: string, boundaryId: string, id: string, count?: string) {
		return this.http.delete<void>(`${this.url(projectId, boundaryId)}/${encodeURIComponent(id)}`, { params: count ? { count } : {} });
	}
}
