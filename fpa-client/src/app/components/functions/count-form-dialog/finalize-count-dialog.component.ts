import { Component } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MatDialogModule } from '@angular/material/dialog';

@Component({
	selector: 'app-finalize-count-dialog',
	imports: [MatButtonModule, MatDialogModule],
	template: `
		<h2 mat-dialog-title i18n="@@finalizeCount">Finalize count</h2>
		<mat-dialog-content i18n="@@finalizeCountHelp">Finalization preserves the measured functions and factors for historical comparison. This count becomes read-only. Finalizing a development or enhancement count also creates a read-only application baseline.</mat-dialog-content>
		<mat-dialog-actions align="end">
			<button mat-button mat-dialog-close i18n="@@cancel">Cancel</button>
			<button mat-flat-button [mat-dialog-close]="true" i18n="@@finalizeCount">Finalize count</button>
		</mat-dialog-actions>`,
})
export class FinalizeCountDialogComponent {}
