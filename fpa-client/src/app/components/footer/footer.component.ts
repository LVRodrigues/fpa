import { Component, ChangeDetectionStrategy, inject } from '@angular/core';
import { MatToolbarModule } from '@angular/material/toolbar';
import { environment } from '../../../environments/environment';
import { CommonModule } from '@angular/common';
import { AuthService } from '../../services/auth.service';
import { RouterLink } from '@angular/router';

@Component({
	selector: 'app-footer',
	imports: [MatToolbarModule, CommonModule, RouterLink],
	templateUrl: './footer.component.html',
	changeDetection: ChangeDetectionStrategy.Eager,
	styleUrl: './footer.component.scss'
})
export class FooterComponent {
	readonly auth = inject(AuthService);

	version = environment.version;
	release = environment.release;
}
