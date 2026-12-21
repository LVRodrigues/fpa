import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { MAT_DIALOG_DATA, MatDialogRef } from '@angular/material/dialog';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { environment } from '../../../../environments/environment';
import { FunctionDeleteDialogComponent } from './function-delete-dialog.component';

const url = `${environment.apiBaseUrl}/projects/project-a/frontiers/boundary-a/functions/data-a`;

describe('FunctionDeleteDialogComponent', () => {
	it('warns about references and deletes the scoped data function after confirmation', async () => {
		const dialog = { close: jasmine.createSpy('close'), disableClose: false };
		await TestBed.configureTestingModule({ imports: [FunctionDeleteDialogComponent], providers: [provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations(),
			{ provide: MAT_DIALOG_DATA, useValue: { projectId: 'project-a', boundaryId: 'boundary-a', record: { type: 'ALI', id: 'data-a', name: 'Stock', description: null, rlrs: [] } } },
			{ provide: MatDialogRef, useValue: dialog },
		] }).compileComponents();
		const fixture = TestBed.createComponent(FunctionDeleteDialogComponent);
		fixture.detectChanges();
		const http = TestBed.inject(HttpTestingController);
		expect(fixture.nativeElement.textContent).toContain('references to this function');
		http.expectNone(url);
		fixture.componentInstance.remove();
		const request = http.expectOne(url);
		expect(request.request.method).toBe('DELETE');
		request.flush(null, { status: 204, statusText: 'No Content' });
		expect(dialog.close).toHaveBeenCalledOnceWith(true);
		http.verify();
	});
});
