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
		expect(create.request.body).toEqual({ ALI: { name: 'Inventory', description: null, count_action: 'regular', previous_points: null, rlrs: dataFunction.rlrs } });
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
		expect(update.request.body).toEqual({ ALI: { name: 'Updated', description: null, count_action: 'regular', previous_points: null, rlrs: dataFunction.rlrs } });
		update.flush({ ALI: { ...dataFunction, name: 'Updated' } });
	});

	it('loads reference options and submits selected and specific DERs without a manual count', () => {
		const component = setup({ type: 'EE', id: 'transaction-a', name: 'Register', description: null, count_action: 'regular', previous_points: null, alrs: [dataFunction] });
		const http = TestBed.inject(HttpTestingController);
		http.expectOne(req => req.url === url && req.params.get('type') === 'ALI').flush({ pages: 0, index: 1, records: 0, size: 0, items: [] });
		http.expectOne(req => req.url === url && req.params.get('type') === 'AIE').flush({ pages: 1, index: 1, records: 1, size: 1, items: [{ AIE: { ...dataFunction, id: 'data-b' } }] });
		expect(component.references().map(item => item.id)).toEqual(['data-a', 'data-b']);
		component.toggleReference('data-b', true);
		component.save();
		expect(component.derError()).toBeTrue();
		http.expectNone(`${url}/transaction-a`);
		component.toggleDer('data-a', 'Record', 'Field', true);
		component.toggleDer('data-b', 'Record', 'Field', true);
		component.addSpecificDer();
		component.form.controls.specificDers.at(0).controls.name.setValue('Confirmation');
		expect(component.derTotal()).toBe(2);
		component.save();
		const update = http.expectOne(`${url}/transaction-a`);
		expect(update.request.body).toEqual({ EE: { name: 'Register', description: null, count_action: 'regular', previous_points: null, alrs: [{ id: 'data-a' }, { id: 'data-b' }], der_details: { selected: [{ function: 'data-a', rlr: 'Record', name: 'Field' }, { function: 'data-b', rlr: 'Record', name: 'Field' }], specific: [{ name: 'Confirmation', description: null }] } } });
		update.flush({ EE: { id: 'transaction-a', name: 'Register', description: null, der_count: 2, alrs: [{ ALI: dataFunction }], der_details: update.request.body.EE.der_details } });
	});
	it('restores saved DER selections, counts repeated attributes once per file and removes selections when the ALR is removed', () => {
		const file = { ...dataFunction, rlrs: [...dataFunction.rlrs, { name: 'Other record', description: null, ders: [{ name: 'Field', description: null }] }] };
		const selected = [{ function: 'data-a', rlr: 'Record', name: 'Field' }, { function: 'data-a', rlr: 'Other record', name: 'Field' }];
		const component = setup({ type: 'SE', id: 'transaction-a', name: 'Report', description: null, alrs: [file], der_count: 2,
			der_details: { selected, specific: [{ name: 'Calculated total', description: null }] } });
		const http = TestBed.inject(HttpTestingController);
		http.expectOne(req => req.url === url && req.params.get('type') === 'ALI').flush({ pages: 1, index: 1, items: [{ ALI: file }] });
		http.expectOne(req => req.url === url && req.params.get('type') === 'AIE').flush({ pages: 0, index: 1, items: [] });
		expect(component.derTotal()).toBe(2);
		expect(component.isDerSelected('data-a', 'Other record', 'Field')).toBeTrue();
		component.toggleReference('data-a', false);
		expect(component.form.controls.selectedDers.value).toEqual([]);
		expect(component.derTotal()).toBe(1);
		component.save();
		const update = http.expectOne(`${url}/transaction-a`);
		expect(update.request.body.SE.der_details).toEqual({ selected: [], specific: [{ name: 'Calculated total', description: null }] });
		update.flush({ SE: { id: 'transaction-a', name: 'Report', description: null, alrs: [], der_count: 1, der_details: update.request.body.SE.der_details } });
	});

	it('keeps the legacy count visible, blocks stale selections and duplicate specific DERs', () => {
		const component = setup({ type: 'CE', id: 'transaction-a', name: 'Query', description: null, alrs: [dataFunction], der_count: null,
			der_details: { selected: [{ function: 'data-a', rlr: 'Record', name: 'Renamed' }], specific: [{ name: 'Message', description: null }] } });
		const http = TestBed.inject(HttpTestingController);
		http.expectOne(req => req.url === url && req.params.get('type') === 'ALI').flush({ pages: 1, index: 1, items: [{ ALI: dataFunction }] });
		http.expectOne(req => req.url === url && req.params.get('type') === 'AIE').flush({ pages: 0, index: 1, items: [] });
		expect(component.staleDers().length).toBe(1);
		component.save();
		http.expectNone(`${url}/transaction-a`);
		component.toggleDer('data-a', 'Record', 'Renamed', false);
		component.addSpecificDer();
		component.form.controls.specificDers.at(1).controls.name.setValue(' message ');
		expect(component.form.controls.specificDers.hasError('duplicateNames')).toBeTrue();
		component.save();
		http.expectNone(`${url}/transaction-a`);
		expect(component.derTotal()).toBe(1);
	});

});
