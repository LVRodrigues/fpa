import { HttpClient, HttpParams } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { environment } from '../../environments/environment';
import { Page } from './page';

export type CountType = 'application' | 'development' | 'enhancement';
export const countTypeLabels: Record<CountType, string> = {
	application: $localize`:@@countApplication:Application`,
	development: $localize`:@@countDevelopment:Development`,
	enhancement: $localize`:@@countEnhancement:Enhancement`,
};
export const COUNT_TYPES = Object.keys(countTypeLabels) as CountType[];

export interface ProjectInput {
	name: string;
	description: string | null;
	count_type?: CountType;
}

export interface Project extends ProjectInput {
	can_manage?: boolean;
	project: string;
	time: string;
}

export interface ProjectPage extends Page<Project> {
	can_manage: boolean;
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

	get(id: string) {
		return this.http.get<Project>(`${this.url}/${encodeURIComponent(id)}`);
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
