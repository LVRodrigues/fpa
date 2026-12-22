import { HttpClient, HttpParams } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { EMPTY, expand, reduce } from 'rxjs';
import { environment } from '../../environments/environment';
import { Page } from './page';

export interface BoundaryInput {
	name: string;
	description: string | null;
	use_adjustment_factors?: boolean;
	use_empirical_factors?: boolean;
}

export interface Boundary extends BoundaryInput {
	frontier: string;
}

@Injectable({ providedIn: 'root' })
export class BoundariesService {
	private readonly http = inject(HttpClient);
	private readonly projectsUrl = `${environment.apiBaseUrl}/projects`;

	private url(projectId: string): string {
		return `${this.projectsUrl}/${encodeURIComponent(projectId)}/frontiers`;
	}

	list(projectId: string, page: number, size: number, name: string) {
		let params = new HttpParams().set('page', page).set('size', size);
		if (name) {
			params = params.set('name', name);
		}
		return this.http.get<Page<Boundary>>(this.url(projectId), { params });
	}

	all(projectId: string) {
		return this.list(projectId, 1, 50, '').pipe(
			expand(page => page.index < page.pages ? this.list(projectId, page.index + 1, 50, '') : EMPTY),
			reduce((items, page) => items.concat(page.items), [] as Boundary[]),
		);
	}

	get(projectId: string, boundaryId: string) {
		return this.http.get<Boundary>(`${this.url(projectId)}/${encodeURIComponent(boundaryId)}`);
	}

	create(projectId: string, boundary: BoundaryInput) {
		return this.http.post<Boundary>(this.url(projectId), boundary);
	}

	update(projectId: string, boundaryId: string, boundary: BoundaryInput) {
		return this.http.put<Boundary>(`${this.url(projectId)}/${encodeURIComponent(boundaryId)}`, boundary);
	}

	remove(projectId: string, boundaryId: string) {
		return this.http.delete<void>(`${this.url(projectId)}/${encodeURIComponent(boundaryId)}`);
	}
}
