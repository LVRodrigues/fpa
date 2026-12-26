import { Component, ChangeDetectionStrategy } from '@angular/core';
import { MatToolbarModule } from '@angular/material/toolbar';
import { environment } from '../../../environments/environment';
import { CommonModule } from '@angular/common';
import { RouterLink } from '@angular/router';

@Component({
	selector: 'app-footer',
	imports: [MatToolbarModule, CommonModule, RouterLink],
	templateUrl: './footer.component.html',
	changeDetection: ChangeDetectionStrategy.Eager,
	styleUrl: './footer.component.scss'
})
export class FooterComponent {

	version = environment.version;
	release = environment.release;
}
