import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { MAT_DIALOG_DATA, MatDialogRef } from '@angular/material/dialog';
import { provideNoopAnimations } from '@angular/platform-browser/animations';
import { environment } from '../../../../environments/environment';
import { DataFunction, FunctionRecord } from '../../../services/functions.service';
import { FunctionFormDialogComponent } from './function-form-dialog.component';

const url = `${environment.apiBaseUrl}/projects/project-a/frontiers/boundary-a/functions`;
const dataFunction: DataFunction = { type: 'ALI', id: 'data-a', name: 'Inventory', description: null, rlrs: [{ name: 'Record', description: null, ders: [{ name: 'Field', description: null }] }] };

describe('FunctionFormDialogComponent', () => {
	let dialog: { close: jasmine.Spy; disableClose: boolean };

	function setup(record: FunctionRecord | null) {
		TestBed.overrideProvider(MAT_DIALOG_DATA, { useValue: { projectId: 'project-a', boundaryId: 'boundary-a', record } });
		const fixture = TestBed.createComponent(FunctionFormDialogComponent);
		fixture.detectChanges();
		return fixture.componentInstance;
	}

	beforeEach(async () => {
		dialog = { close: jasmine.createSpy('close'), disableClose: false };
		await TestBed.configureTestingModule({
			imports: [FunctionFormDialogComponent],
			providers: [provideHttpClient(), provideHttpClientTesting(), provideNoopAnimations(),
				{ provide: MAT_DIALOG_DATA, useValue: {} }, { provide: MatDialogRef, useValue: dialog }],
		}).compileComponents();
	});

	afterEach(() => TestBed.inject(HttpTestingController).verify());

	it('validates nested names, adds RLR and DER, and sends a data function', () => {
		const component = setup(null);
		const http = TestBed.inject(HttpTestingController);
		component.form.controls.name.setValue('Inventory');
		component.addRecord();
		const record = component.form.controls.rlrs.at(0);
		record.controls.name.setValue('Record');
		component.addElement(record);
		record.controls.ders.at(0).controls.name.setValue('Field');
		component.addElement(record);
		record.controls.ders.at(1).controls.name.setValue(' Field ');
		component.save();
		expect(record.controls.ders.hasError('duplicateNames')).toBeTrue();
		http.expectNone(url);
		component.removeElement(record, 1);
		component.save();
		const create = http.expectOne(url);
		expect(create.request.body).toEqual({ ALI: { name: 'Inventory', description: null, rlrs: dataFunction.rlrs } });
		create.flush({ ALI: dataFunction });
		expect(dialog.close).toHaveBeenCalledOnceWith(true);
	});

	it('locks the type when editing and preserves nested existing data', () => {
		const component = setup(dataFunction);
		const http = TestBed.inject(HttpTestingController);
		expect(component.form.controls.type.disabled).toBeTrue();
		expect(component.form.controls.rlrs.at(0).controls.ders.at(0).controls.name.value).toBe('Field');
		component.form.controls.name.setValue('Updated');
		component.save();
		const update = http.expectOne(`${url}/${dataFunction.id}`);
		expect(update.request.body).toEqual({ ALI: { name: 'Updated', description: null, rlrs: dataFunction.rlrs } });
		update.flush({ ALI: { ...dataFunction, name: 'Updated' } });
	});

	it('loads reference options, retains pre-existing references, and submits only selected IDs', () => {
		const component = setup({ type: 'EE', id: 'transaction-a', name: 'Register', description: null, alrs: [dataFunction] });
		const http = TestBed.inject(HttpTestingController);
		http.expectOne(req => req.url === url && req.params.get('type') === 'ALI').flush({ pages: 0, index: 1, records: 0, size: 0, items: [] });
		http.expectOne(req => req.url === url && req.params.get('type') === 'AIE').flush({ pages: 1, index: 1, records: 1, size: 1, items: [{ AIE: { ...dataFunction, id: 'data-b' } }] });
		expect(component.references().map(item => item.id)).toEqual(['data-a', 'data-b']);
		component.toggleReference('data-b', true);
		component.save();
		const update = http.expectOne(`${url}/transaction-a`);
		expect(update.request.body).toEqual({ EE: { name: 'Register', description: null, alrs: [{ id: 'data-a' }, { id: 'data-b' }] } });
		update.flush({ EE: { id: 'transaction-a', name: 'Register', description: null, alrs: [{ ALI: dataFunction }] } });
	});
});
