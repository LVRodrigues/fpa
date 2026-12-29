import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { environment } from '../../../environments/environment';
import { UsersComponent } from './users.component';

describe('UsersComponent', () => {
	const url = `${environment.apiBaseUrl}/users`;
	const admin = { id: 'a', username: 'admin', groups: ['administrators'], self: true, administrator: true };
	const member = { id: 'b', username: 'user', groups: ['users', 'team'], self: false, administrator: false };

	it('requires confirmation, protects the current account and applies the returned membership', () => {
		TestBed.configureTestingModule({
			imports: [UsersComponent],
			providers: [provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations()],
		});
		const http = TestBed.inject(HttpTestingController);
		const fixture = TestBed.createComponent(UsersComponent);
		fixture.detectChanges();
		http.expectOne(req => req.method === 'GET' && req.url === url)
			.flush({ records: 2, items: [admin, member] });
		fixture.detectChanges();
		const rows = fixture.nativeElement.querySelectorAll('tbody tr');
		expect(rows[0].querySelector('button')).toBeNull();
		rows[1].querySelector('button').click();
		fixture.detectChanges();
		http.expectNone(req => req.method === 'PUT');
		fixture.nativeElement.querySelector('.confirmation button:last-child').click();
		const change = http.expectOne(`${url}/b/group`);
		expect(change.request.body).toEqual({ group: 'administrators' });
		change.flush({ ...member, groups: ['administrators', 'team'], administrator: true });
		fixture.detectChanges();
		expect(rows[1].textContent).toContain('Administrators, team');
		expect(rows[1].textContent).toContain('Demote');
		rows[1].querySelector('button').click();
		fixture.detectChanges();
		fixture.nativeElement.querySelector('.confirmation button:first-of-type').click();
		fixture.detectChanges();
		expect(fixture.nativeElement.querySelector('.confirmation')).toBeNull();
		http.verify();
	});
});
