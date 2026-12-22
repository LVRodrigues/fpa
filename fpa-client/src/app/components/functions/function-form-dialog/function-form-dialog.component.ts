import { HttpErrorResponse } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, computed, DestroyRef, inject, signal } from '@angular/core';
import { takeUntilDestroyed, toSignal } from '@angular/core/rxjs-interop';
import { AbstractControl, FormArray, FormControl, FormGroup, ReactiveFormsModule, ValidationErrors, Validators } from '@angular/forms';
import { MatButtonModule } from '@angular/material/button';
import { MatCheckboxModule } from '@angular/material/checkbox';
import { MAT_DIALOG_DATA, MatDialogModule, MatDialogRef } from '@angular/material/dialog';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatIconModule } from '@angular/material/icon';
import { MatInputModule } from '@angular/material/input';
import { MatSelectModule } from '@angular/material/select';
import { DataElement, DataFunction, FUNCTION_TYPES, FunctionInput, FunctionRecord, FunctionsService, FunctionType, isDataFunction, LogicalRecord, ReferencedDER } from '../../../services/functions.service';

export interface FunctionFormDialogData {
	projectId: string;
	boundaryId: string;
	record: FunctionRecord | null;
}

type ElementForm = FormGroup<{ name: FormControl<string>; description: FormControl<string> }>;
type RecordForm = FormGroup<{ name: FormControl<string>; description: FormControl<string>; ders: FormArray<ElementForm> }>;

function nameControl(value = '') {
	return new FormControl(value, { nonNullable: true, validators: [Validators.required, Validators.pattern(/\S/), Validators.maxLength(255)] });
}

function descriptionControl(value: string | null = null) {
	return new FormControl(value ?? '', { nonNullable: true });
}

function uniqueNames(control: AbstractControl): ValidationErrors | null {
	const names = (control as FormArray<ElementForm | RecordForm>).controls.map(item => item.controls.name.value.trim()).filter(Boolean);
	return new Set(names).size === names.length ? null : { duplicateNames: true };
}

function uniqueSpecificNames(control: AbstractControl): ValidationErrors | null {
	const names = (control as FormArray<ElementForm>).controls.map(item => item.controls.name.value.trim().toLowerCase()).filter(Boolean);
	return new Set(names).size === names.length ? null : { duplicateNames: true };
}

function derKey(der: ReferencedDER): string {
	return JSON.stringify([der.function, der.rlr, der.name]);
}

function elementForm(element?: DataElement): ElementForm {
	return new FormGroup({ name: nameControl(element?.name), description: descriptionControl(element?.description) });
}

function recordForm(record?: LogicalRecord): RecordForm {
	return new FormGroup({
		name: nameControl(record?.name),
		description: descriptionControl(record?.description),
		ders: new FormArray(record?.ders.map(element => elementForm(element)) ?? [], { validators: uniqueNames }),
	});
}

@Component({
	selector: 'app-function-form-dialog',
	imports: [ReactiveFormsModule, MatButtonModule, MatCheckboxModule, MatDialogModule, MatFormFieldModule, MatIconModule, MatInputModule, MatSelectModule],
	templateUrl: './function-form-dialog.component.html',
	styleUrl: './function-form-dialog.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FunctionFormDialogComponent {
	private readonly service = inject(FunctionsService);
	private readonly dialogRef = inject<MatDialogRef<FunctionFormDialogComponent, boolean>>(MatDialogRef);
	private readonly destroyRef = inject(DestroyRef);
	readonly data = inject<FunctionFormDialogData>(MAT_DIALOG_DATA);
	readonly record = this.data.record;
	private readonly transaction = this.record && !isDataFunction(this.record) ? this.record : null;
	readonly legacyDerCount = this.transaction && !this.transaction.der_details ? this.transaction.der_count ?? null : null;
	readonly derError = signal(false);
	readonly types = FUNCTION_TYPES;
	readonly type = signal<FunctionType>(this.record?.type ?? 'ALI');
	readonly dataType = computed(() => this.type() === 'ALI' || this.type() === 'AIE');
	readonly saving = signal(false);
	readonly error = signal('');
	readonly references = signal<DataFunction[]>(this.record && !isDataFunction(this.record) ? this.record.alrs : []);
	readonly referencesLoading = signal(false);
	readonly referencesError = signal(false);
	readonly referencesLoaded = signal(false);
	readonly referenceSearch = signal('');
	readonly filteredReferences = computed(() => {
		const search = this.referenceSearch().trim().toLocaleLowerCase();
		return this.references().filter(reference => `${reference.type} ${reference.name}`.toLocaleLowerCase().includes(search));
	});
	readonly form = new FormGroup({
		type: new FormControl<FunctionType>(this.record?.type ?? 'ALI', { nonNullable: true }),
		name: nameControl(this.record?.name),
		description: descriptionControl(this.record?.description),
		rlrs: new FormArray<RecordForm>(this.record && isDataFunction(this.record) ? this.record.rlrs.map(recordForm) : [], { validators: uniqueNames }),
		selectedDers: new FormControl<ReferencedDER[]>(this.transaction?.der_details?.selected ?? [], { nonNullable: true }),
		specificDers: new FormArray<ElementForm>(this.transaction?.der_details?.specific.map(elementForm) ?? [], { validators: uniqueSpecificNames }),
		alrs: new FormControl<string[]>(this.record && !isDataFunction(this.record) ? this.record.alrs.map(reference => reference.id) : [], { nonNullable: true }),
	});
	private readonly formChanges = toSignal(this.form.valueChanges, { initialValue: this.form.value });
	readonly selectedFiles = computed(() => {
		this.formChanges();
		return this.references().filter(file => this.form.controls.alrs.value.includes(file.id));
	});
	readonly staleDers = computed(() => {
		this.formChanges();
		const available = new Set(this.selectedFiles().flatMap(file => file.rlrs.flatMap(rlr =>
			rlr.ders.map(der => derKey({ function: file.id, rlr: rlr.name, name: der.name })))));
		return this.form.controls.selectedDers.value.filter(der => !available.has(derKey(der)));
	});
	readonly derTotal = computed(() => {
		this.formChanges();
		const stale = new Set(this.staleDers().map(derKey));
		const selected = new Set(this.form.controls.selectedDers.value.filter(der => !stale.has(derKey(der)))
			.map(der => JSON.stringify([der.function, der.name.trim().toLowerCase()])));
		const specific = new Set(this.form.controls.specificDers.controls.map(item => item.controls.name.value.trim().toLowerCase()).filter(Boolean));
		return selected.size + specific.size;
	});

	constructor() {
		this.configureType(this.form.controls.type.value);
		this.form.controls.type.valueChanges.pipe(takeUntilDestroyed(this.destroyRef)).subscribe(type => this.configureType(type));
	}

	private configureType(type: FunctionType): void {
		this.type.set(type);
		if (this.record) {
			this.form.controls.type.disable({ emitEvent: false });
		}
		if (this.dataType()) {
			this.form.controls.rlrs.enable({ emitEvent: false });
			this.form.controls.alrs.disable({ emitEvent: false });
			this.form.controls.selectedDers.disable({ emitEvent: false });
			this.form.controls.specificDers.disable({ emitEvent: false });
		} else {
			this.form.controls.rlrs.disable({ emitEvent: false });
			this.form.controls.alrs.enable({ emitEvent: false });
			this.form.controls.selectedDers.enable({ emitEvent: false });
			this.form.controls.specificDers.enable({ emitEvent: false });
			if (!this.referencesLoaded() && !this.referencesLoading()) {
				this.loadReferences();
			}
		}
	}

	loadReferences(): void {
		this.referencesError.set(false);
		this.referencesLoading.set(true);
		this.service.dataFunctions(this.data.projectId, this.data.boundaryId).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: references => {
				// Preserve references already attached to this transaction even if they belong to a different boundary.
				const existing = this.record && !isDataFunction(this.record) ? this.record.alrs : [];
				const options = new Map([...existing, ...references].map(reference => [reference.id, reference]));
				this.references.set([...options.values()]);
				this.referencesLoaded.set(true);
				this.referencesLoading.set(false);
			},
			error: () => {
				this.referencesError.set(true);
				this.referencesLoading.set(false);
			},
		});
	}

	addRecord(): void {
		this.form.controls.rlrs.push(recordForm());
	}

	removeRecord(index: number): void {
		this.form.controls.rlrs.removeAt(index);
	}

	addElement(record: RecordForm): void {
		record.controls.ders.push(elementForm());
	}

	removeElement(record: RecordForm, index: number): void {
		record.controls.ders.removeAt(index);
	}

	toggleReference(id: string, checked: boolean): void {
		const control = this.form.controls.alrs;
		const ids = new Set(control.value);
		if (checked) {
			ids.add(id);
		} else {
			ids.delete(id);
			this.form.controls.selectedDers.setValue(this.form.controls.selectedDers.value.filter(der => der.function !== id));
		}
		control.setValue([...ids]);
		control.markAsDirty();
	}

	isDerSelected(file: string, rlr: string, name: string): boolean {
		const key = derKey({ function: file, rlr, name });
		return this.form.controls.selectedDers.value.some(der => derKey(der) === key);
	}

	toggleDer(file: string, rlr: string, name: string, checked: boolean): void {
		const der = { function: file, rlr, name };
		const control = this.form.controls.selectedDers;
		const remaining = control.value.filter(item => derKey(item) !== derKey(der));
		control.setValue(checked ? [...remaining, der] : remaining);
		control.markAsDirty();
	}

	addSpecificDer(): void {
		this.form.controls.specificDers.push(elementForm());
	}

	removeSpecificDer(index: number): void {
		this.form.controls.specificDers.removeAt(index);
	}

	private normalizedElement(element: { name: string; description: string }): DataElement {
		return { name: element.name.trim(), description: element.description.trim() || null };
	}

	save(): void {
		if (this.saving() || (!this.dataType() && !this.referencesLoaded())) {
			return;
		}
		this.derError.set(!this.dataType() && (this.derTotal() < 1 || this.staleDers().length > 0));
		if (this.form.invalid || this.derError()) {
			this.form.markAllAsTouched();
			return;
		}
		const { type, name, description, rlrs, alrs, selectedDers, specificDers } = this.form.getRawValue();
		const fields = this.normalizedElement({ name, description });
		const input: FunctionInput = type === 'ALI' || type === 'AIE'
			? { ...fields, type, rlrs: rlrs.map(record => ({ ...this.normalizedElement(record), ders: record.ders.map(element => this.normalizedElement(element)) })) }
			: { ...fields, type, alrs: alrs.map(id => ({ id })), der_details: { selected: selectedDers, specific: specificDers.map(element => this.normalizedElement(element)) } };
		this.error.set('');
		this.saving.set(true);
		this.form.disable({ emitEvent: false });
		this.dialogRef.disableClose = true;
		const request = this.record
			? this.service.update(this.data.projectId, this.data.boundaryId, this.record.id, input)
			: this.service.create(this.data.projectId, this.data.boundaryId, input);
		request.pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: () => this.dialogRef.close(true),
			error: (response: HttpErrorResponse) => {
				this.saving.set(false);
				this.dialogRef.disableClose = false;
				this.form.enable({ emitEvent: false });
				this.configureType(type);
				if (response.status === 409) {
					this.error.set($localize`:@@functionSaveConflict:A function or reference with this name already exists.`);
				} else if (response.status === 404) {
					this.error.set($localize`:@@functionNotFound:This function no longer exists.`);
				} else if (response.status === 406) {
					this.error.set($localize`:@@transactionDerSaveError:Check the selected and specific DERs; the referenced fields must still exist.`);
				} else if (response.status === 401) {
					this.error.set($localize`:@@projectSessionExpired:Your session has expired. Sign in again.`);
				} else {
					this.error.set($localize`:@@functionSaveError:Could not save the function. Please try again.`);
				}
			},
		});
	}
}
