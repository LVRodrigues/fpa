import { HttpClient } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { forkJoin, map, of, switchMap } from 'rxjs';
import { environment } from '../../environments/environment';
import { Boundary, BoundariesService } from './boundaries.service';
import type { BoundaryMeasurement, FunctionMeasurement } from './function-points';
import type { CountType } from './projects.service';

export interface CountInput {
	name: string;
	stage: string;
	count_type: CountType;
	use_adjustment_factors: boolean;
	use_empirical_factors: boolean;
	source_count?: string | null;
}

export type FinalCountResult = Omit<BoundaryMeasurement, 'boundary' | 'count' | 'countType' | 'functions'> & {
	functions: (Omit<FunctionMeasurement, 'function'> & { id: string })[];
};

export interface FrontierCount extends CountInput {
	count_id: string;
	generated_application?: boolean;
	frontier: string;
	created_at: string;
	closed_at: string | null;
	result?: FinalCountResult | null;
	original_result?: FinalCountResult | null;
	reconciled_at?: string | null;
}

export interface BoundaryCounts { boundary: Boundary; counts: FrontierCount[] }

export function isApplicationBaseline(count: FrontierCount): boolean {
	return count.count_type === 'application' && !!count.closed_at;
}

export function countName(count: FrontierCount): string {
	const name = (count.count_id === count.frontier || count.generated_application && count.source_count === count.frontier) && count.name === 'Initial count' ? $localize`:@@initialCount:Initial count` : count.name;
	return count.generated_application ? $localize`:@@generatedApplicationName:Application baseline — ${name}:source:` : name;
}

export function countStage(count: FrontierCount): string {
	return count.stage || $localize`:@@unspecifiedStage:Unspecified stage`;
}

@Injectable({ providedIn: 'root' })
export class CountsService {
	private readonly http = inject(HttpClient);
	private readonly boundaries = inject(BoundariesService);

	private url(project: string, boundary: string): string {
		return `${environment.apiBaseUrl}/projects/${encodeURIComponent(project)}/frontiers/${encodeURIComponent(boundary)}/counts`;
	}

	list(project: string, boundary: string) {
		return this.http.get<FrontierCount[]>(this.url(project, boundary));
	}

	project(project: string) {
		return this.boundaries.all(project).pipe(switchMap(boundaries => boundaries.length
			? forkJoin(boundaries.map(boundary => this.list(project, boundary.frontier).pipe(map(counts => ({ boundary, counts })))))
			: of([] as BoundaryCounts[])));
	}

	create(project: string, boundary: string, input: CountInput) {
		return this.http.post<FrontierCount>(this.url(project, boundary), input);
	}

	update(project: string, boundary: string, count: string, input: CountInput) {
		return this.http.put<FrontierCount>(`${this.url(project, boundary)}/${encodeURIComponent(count)}`, input);
	}

	reconcile(project: string, boundary: string, count: string) {
		return this.http.post<FrontierCount>(`${this.url(project, boundary)}/${encodeURIComponent(count)}/reconcile`, {});
	}

	application(project: string, boundary: string, count: string) {
		return this.http.post<FrontierCount>(`${this.url(project, boundary)}/${encodeURIComponent(count)}/application`, {});
	}

	finalize(project: string, boundary: string, count: string) {
		return this.http.post<FrontierCount>(`${this.url(project, boundary)}/${encodeURIComponent(count)}/finalize`, {});
	}
}
