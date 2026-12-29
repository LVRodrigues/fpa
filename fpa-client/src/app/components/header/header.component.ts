import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RouterLink, RouterLinkActive } from '@angular/router';
import { MatDialog, MatDialogModule } from '@angular/material/dialog';
import { MatToolbarModule } from '@angular/material/toolbar';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { MatDividerModule } from '@angular/material/divider';
import { AppComponent } from '../../app.component';
import { AuthService } from '../../services/auth.service';
import { MenuComponent } from "../menu/menu.component";

@Component({
	selector: 'app-header',
	imports: [MatToolbarModule, MatButtonModule, MatIconModule, MatDividerModule, MatDialogModule, MenuComponent, RouterLink, RouterLinkActive],
	templateUrl: './header.component.html',
	styleUrl: './header.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HeaderComponent {
	private readonly dialog = inject(MatDialog);

	title: String | undefined = "";

	constructor(
		private app: AppComponent,
		readonly auth: AuthService
	) {
		this.title = app.title;
	}

	signin(): void {
		this.auth.login();
	}

	async changePassword(): Promise<void> {
		const { ChangePasswordComponent } = await import('../change-password/change-password.component');
		this.dialog.open(ChangePasswordComponent, { width: '440px', maxWidth: 'calc(100vw - 24px)' });
	}

	signout(): void {
		this.auth.logout();
	}

	async openPersonalData(): Promise<void> {
		const { PersonalDataComponent } = await import('../personal-data/personal-data.component');
		this.dialog.open(PersonalDataComponent, { width: '640px', maxWidth: 'calc(100vw - 24px)' });
	}

	isAuthenticated(): boolean {
		return this.auth.isAuthenticated();
	}

	username(): string | undefined {
		return this.auth.username();
	}
}
