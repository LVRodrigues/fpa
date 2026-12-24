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
import { catchError, concatMap, from, map, of, switchMap, toArray } from 'rxjs';
import { allowedCountActions, CountAction, countActionLabels, DataElement, DataFunction, FUNCTION_TYPES, FunctionInput, FunctionRecord, FunctionsService, FunctionType, isDataFunction, LogicalRecord, logicalDerKey, ReferencedDER } from '../../../services/functions.service';
import { CountType } from '../../../services/projects.service';
import { functionWeights, measureFunction } from '../../../services/function-points';

export interface FunctionFormDialogData {
	projectId: string;
	boundaryId: string;
	record: FunctionRecord | null;
	countType?: CountType;
	countId?: string;
	sourceCount?: string | null;
}

type ElementForm = FormGroup<{ name: FormControl<string>; description: FormControl<string>; logical_key: FormControl<string> }>;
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
	const names = (control as FormArray<ElementForm>).controls.map(item => item.getRawValue()).filter(item => item.name.trim()).map(item => JSON.stringify([item.name.trim().toLowerCase(), logicalDerKey(item)]));
	return new Set(names).size === names.length ? null : { duplicateNames: true };
}

function derKey(der: ReferencedDER): string {
	return JSON.stringify([der.function, der.rlr, der.name]);
}

function elementForm(element?: DataElement): ElementForm {
	return new FormGroup({ name: nameControl(element?.name), description: descriptionControl(element?.description), logical_key: new FormControl(element?.logical_key ?? '', { nonNullable: true, validators: [Validators.maxLength(255)] }) });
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
	readonly countType = this.data.countType ?? 'application';
	readonly automaticComparison = this.countType === 'enhancement' && !!this.data.sourceCount;
	readonly actions: CountAction[] = this.automaticComparison
		? this.record?.baseline_function_id ? ['regular', 'changed', 'deleted'] : ['added', 'conversion']
		: allowedCountActions(this.countType);
	readonly actionLabels = countActionLabels;
	readonly pointOptions = computed(() => Object.values(functionWeights[this.type()]));
	private readonly submitted = signal(false);
	private readonly transaction = this.record && !isDataFunction(this.record) ? this.record : null;
	readonly legacyDerCount = this.transaction && !this.transaction.der_details ? this.transaction.der_count ?? null : null;
	readonly types = FUNCTION_TYPES;
	readonly type = signal<FunctionType>(this.record?.type ?? 'ALI');
	readonly dataType = computed(() => this.type() === 'ALI' || this.type() === 'AIE');
	readonly saving = signal(false);
	readonly error = signal('');
	readonly generateTransactions = signal(false);
	readonly generationPartial = signal(false);
	readonly operations = [
		{ label: $localize`:@@crudCreate:Include`, type: 'EE' as const, enabled: signal(true), fields: signal<string[] | null>(null) },
		{ label: $localize`:@@crudRead:Consult`, type: 'CE' as const, enabled: signal(true), fields: signal<string[] | null>(null) },
		{ label: $localize`:@@crudUpdate:Update`, type: 'EE' as const, enabled: signal(false), fields: signal<string[] | null>(null) },
		{ label: $localize`:@@crudDelete:Delete`, type: 'EE' as const, enabled: signal(false), fields: signal<string[] | null>([]) },
	];
	readonly availableOperations = computed(() => this.operations.filter(operation => this.type() === 'ALI' || operation.type === 'CE'));
	readonly maintenanceOperationCount = computed(() => this.availableOperations().filter(operation => operation.type === 'EE' && operation.enabled()).length);
	readonly references = signal<DataFunction[]>(this.record && !isDataFunction(this.record) ? this.record.alrs.filter(item => item.count_action !== 'deleted') : []);
	readonly referencesLoading = signal(false);
	readonly referencesError = signal(false);
	readonly referencesLoaded = signal(false);
	readonly referenceSearch = signal('');
	readonly filteredReferences = computed(() => {
		const search = this.referenceSearch().trim().toLocaleLowerCase();
		return this.references().filter(reference => `${reference.type} ${reference.name}`.toLocaleLowerCase().includes(search));
	});
	readonly form = new FormGroup({
		count_action: new FormControl<CountAction>(this.record?.count_action ?? (this.record || this.countType === 'application' ? 'regular' : 'added'), { nonNullable: true }),
		previous_points: new FormControl<number | null>(this.record?.previous_points ?? (this.automaticComparison && this.record?.baseline_function_id ? measureFunction(this.record).points : null)),
		type: new FormControl<FunctionType>(this.record?.type ?? 'ALI', { nonNullable: true }),
		name: nameControl(this.record?.name),
		description: descriptionControl(this.record?.description),
		rlrs: new FormArray<RecordForm>(this.record && isDataFunction(this.record) ? this.record.rlrs.map(recordForm) : [], { validators: uniqueNames }),
		selectedDers: new FormControl<ReferencedDER[]>(this.transaction?.der_details?.selected ?? [], { nonNullable: true }),
		specificDers: new FormArray<ElementForm>(this.transaction?.der_details?.specific.map(elementForm) ?? [], { validators: uniqueSpecificNames }),
		alrs: new FormControl<string[]>(this.record && !isDataFunction(this.record) ? this.record.alrs.map(reference => reference.id) : [], { nonNullable: true }),
	});
	private readonly formChanges = toSignal(this.form.valueChanges, { initialValue: this.form.value });
	readonly canGenerate = computed(() => {
		this.formChanges();
		return !this.record && this.dataType() && ['regular', 'added'].includes(this.form.controls.count_action.value);
	});
	readonly generationFields = computed(() => {
		this.formChanges();
		return this.form.controls.rlrs.getRawValue().flatMap(record => record.ders
			.filter(element => record.name.trim() && element.name.trim())
			.map(element => ({ key: JSON.stringify([record.name.trim(), element.name.trim()]), rlr: record.name.trim(), name: element.name.trim() })));
	});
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
	readonly derGroups = computed(() => {
		this.formChanges();
		const stale = new Set(this.staleDers().map(derKey));
		const elements = [...this.form.controls.selectedDers.value.filter(der => !stale.has(derKey(der))), ...this.form.controls.specificDers.getRawValue()];
		const groups = new Map<string, number>();
		for (const element of elements) {
			const key = logicalDerKey(element);
			if (element.name.trim() && key) groups.set(key, (groups.get(key) ?? 0) + 1);
		}
		return groups;
	});
	readonly derTotal = computed(() => this.derGroups().size);
	readonly duplicateDers = computed(() => [...this.derGroups()].filter(([, count]) => count > 1));
	readonly countError = computed(() => {
		if (!this.submitted()) return false;
		this.formChanges();
		const action = this.form.controls.count_action.value;
		return !this.actions.includes(action) || (action === 'changed' && !this.pointOptions().includes(this.form.controls.previous_points.value ?? -1));
	});
	readonly derError = computed(() => this.submitted() && !this.dataType() && (this.derTotal() < 1 || this.staleDers().length > 0));
	readonly maintenanceRequired = computed(() => this.submitted() && this.canGenerate() && this.generateTransactions()
		&& this.type() === 'ALI' && this.maintenanceOperationCount() === 0);
	readonly generationInvalid = computed(() => {
		if (!this.submitted() || !this.canGenerate() || !this.generateTransactions()) return false;
		const name = this.form.controls.name.value.trim();
		return this.availableOperations().some(operation => operation.enabled() &&
			(!this.selectedGenerationFields(operation).length || `${operation.label} ${name}`.length > 255));
	});

	get invalidRecordName(): boolean {
		return this.form.controls.rlrs.controls.some(record => record.controls.name.touched && record.controls.name.invalid);
	}

	get duplicateElements(): boolean {
		return this.form.controls.rlrs.controls.some(record => record.controls.ders.hasError('duplicateNames'));
	}

	get invalidElementName(): boolean {
		const invalid = (element: ElementForm) => element.controls.name.touched && element.controls.name.invalid;
		return this.dataType()
			? this.form.controls.rlrs.controls.some(record => record.controls.ders.controls.some(invalid))
			: this.form.controls.specificDers.controls.some(invalid);
	}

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
		this.service.dataFunctions(this.data.projectId, this.data.boundaryId, this.data.countId).pipe(takeUntilDestroyed(this.destroyRef)).subscribe({
			next: references => {
				// Preserve references already attached to this transaction even if they belong to a different boundary.
				const existing = this.record && !isDataFunction(this.record) ? this.record.alrs.filter(item => item.count_action !== 'deleted') : [];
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

	derLogicalKey(file: string, rlr: string, name: string): string {
		return this.form.controls.selectedDers.value.find(der => derKey(der) === derKey({ function: file, rlr, name }))?.logical_key ?? '';
	}

	setDerLogicalKey(file: string, rlr: string, name: string, key: string): void {
		const control = this.form.controls.selectedDers;
		const target = derKey({ function: file, rlr, name });
		control.setValue(control.value.map(der => derKey(der) === target ? { ...der, logical_key: key.trim() || undefined } : der));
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

	selectedGenerationFields(operation: typeof this.operations[number]): string[] {
		const fields = operation.fields();
		return this.generationFields().filter(field => fields === null || fields.includes(field.key)).map(field => field.key);
	}

	private generatedTransactions(file: DataFunction, action: CountAction): FunctionInput[] {
		return this.availableOperations().filter(operation => operation.enabled()).map(operation => ({
			type: operation.type,
			name: `${operation.label} ${file.name}`,
			description: null,
			count_action: action,
			previous_points: null,
			alrs: [{ id: file.id }],
			der_details: {
				selected: this.generationFields().filter(field => this.selectedGenerationFields(operation).includes(field.key))
					.map(field => ({ function: file.id, rlr: field.rlr, name: field.name })),
				specific: [],
			},
		}));
	}

	save(): void {
		if (this.generationPartial() || this.saving() || (!this.dataType() && !this.referencesLoaded())) {
			return;
		}
		this.submitted.set(true);
		this.error.set('');
		if (this.form.invalid || this.derError() || this.countError() || this.maintenanceRequired() || this.generationInvalid()) {
			this.form.markAllAsTouched();
			return;
		}
		const { type, name, description, rlrs, alrs, selectedDers, specificDers, count_action, previous_points } = this.form.getRawValue();
		const fields = { ...this.normalizedElement({ name, description }), count_action, previous_points: count_action === 'changed' ? previous_points : null };
		const input: FunctionInput = type === 'ALI' || type === 'AIE'
			? { ...fields, type, rlrs: rlrs.map(record => ({ ...this.normalizedElement(record), ders: record.ders.map(element => this.normalizedElement(element)) })) }
			: { ...fields, type, alrs: alrs.map(id => ({ id })), der_details: { selected: selectedDers, specific: specificDers.map(element => ({ ...this.normalizedElement(element), ...(element.logical_key.trim() ? { logical_key: element.logical_key.trim() } : {}) })) } };
		const generate = this.canGenerate() && this.generateTransactions();
		this.saving.set(true);
		this.form.disable({ emitEvent: false });
		this.dialogRef.disableClose = true;
		const request = this.record
			? this.service.update(this.data.projectId, this.data.boundaryId, this.record.id, input, this.data.countId)
			: this.service.create(this.data.projectId, this.data.boundaryId, input, this.data.countId);
		request.pipe(
			switchMap(saved => {
				if (!generate || !isDataFunction(saved)) return of([] as string[]);
				return from(this.generatedTransactions(saved, count_action)).pipe(
					concatMap(transaction => this.service.create(this.data.projectId, this.data.boundaryId, transaction, this.data.countId).pipe(
						map(() => ''),
						catchError(() => of(transaction.name)),
					)),
					toArray(),
					map(results => results.filter(Boolean)),
				);
			}),
			takeUntilDestroyed(this.destroyRef),
		).subscribe({
			next: failed => {
				if (!failed.length) {
					this.dialogRef.close(true);
					return;
				}
				this.saving.set(false);
				this.generationPartial.set(true);
				this.error.set($localize`:@@crudPartialFailure:The data function was saved. Check these transactions before creating them again: ${failed.join(', ')}:names:.`);
			},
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
					this.error.set(response.error?.error === 'COUNT_SCOPE_INVALID' ? $localize`:@@countScopeInvalid:Check the count action and previous function points.` : $localize`:@@transactionDerSaveError:Check the selected and specific DERs; the referenced fields must still exist.`);
				} else if (response.status === 401) {
					this.error.set($localize`:@@projectSessionExpired:Your session has expired. Sign in again.`);
				} else {
					this.error.set($localize`:@@functionSaveError:Could not save the function. Please try again.`);
				}
			},
		});
	}
}
