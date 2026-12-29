import { HttpClient } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { environment } from '../../environments/environment';
import { Page } from './page';

export interface Member {
	id: string;
	username: string;
	name: string;
	email: string | null;
	groups: string[];
	self: boolean;
	administrator: boolean;
}

@Injectable({ providedIn: 'root' })
export class UsersService {
	private readonly http = inject(HttpClient);
	private readonly url = `${environment.apiBaseUrl}/users`;

	list(page: number, size: number, name: string) {
		return this.http.get<Page<Member>>(this.url, { params: { page, size, name } });
	}

	changeGroup(member: Member) {
		const group = member.administrator ? 'users' : 'administrators';
		return this.http.put<Member>(`${this.url}/${member.id}/group`, { group });
	}
}
