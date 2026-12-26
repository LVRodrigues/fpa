import { afterNextRender, ChangeDetectionStrategy, Component, ElementRef, viewChild } from '@angular/core';
import { RouterLink } from '@angular/router';

@Component({
	imports: [RouterLink],
	templateUrl: './privacy.component.html',
	styleUrl: './privacy.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush
})
export class PrivacyComponent {
	readonly contact = 'fpa@codesolver.com.br';
	private readonly heading = viewChild.required<ElementRef<HTMLHeadingElement>>('heading');

	constructor() {
		afterNextRender(() => this.heading().nativeElement.focus());
	}
}
