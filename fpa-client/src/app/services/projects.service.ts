import { HttpClient, HttpParams } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { environment } from '../../environments/environment';

export interface ProjectInput {
	name: string;
	description: string | null;
}

export interface Project extends ProjectInput {
	project: string;
	time: string;
}

export interface ProjectPage {
	pages: number;
	index: number;
	size: number;
	records: number;
	items: Project[];
}

@Injectable({ providedIn: 'root' })
export class ProjectsService {
	private readonly http = inject(HttpClient);
	private readonly url = `${environment.apiBaseUrl}/projects`;

	list(page: number, size: number, name: string) {
		let params = new HttpParams().set('page', page).set('size', size);
		if (name) {
			params = params.set('name', name);
		}
		return this.http.get<ProjectPage>(this.url, { params });
	}

	create(project: ProjectInput) {
		return this.http.post<Project>(this.url, project);
	}

	update(id: string, project: ProjectInput) {
		return this.http.put<Project>(`${this.url}/${id}`, project);
	}

	remove(id: string) {
		return this.http.delete<void>(`${this.url}/${id}`);
	}
}
