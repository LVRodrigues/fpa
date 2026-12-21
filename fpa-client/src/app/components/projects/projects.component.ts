import { DatePipe } from '@angular/common';
import { HttpClient, HttpParams } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, DestroyRef, inject, OnInit, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { MatFormFieldModule } from '@angular/material/form-field';
import { MatIconModule } from '@angular/material/icon';
import { MatInputModule } from '@angular/material/input';
import { MatPaginatorIntl, MatPaginatorModule, PageEvent } from '@angular/material/paginator';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { Subscription } from 'rxjs';
import { environment } from '../../../environments/environment';

interface Project {
	project: string;
	name: string;
	description: string | null;
	time: string;
}

interface ProjectPage {
	pages: number;
	index: number;
	size: number;
	records: number;
	items: Project[];
}

function createPaginatorIntl(): MatPaginatorIntl {
	const intl = new MatPaginatorIntl();
	intl.itemsPerPageLabel = $localize`:@@rowsPerPage:Rows per page:`;
	intl.nextPageLabel = $localize`:@@nextPage:Next page`;
	intl.previousPageLabel = $localize`:@@previousPage:Previous page`;
	intl.firstPageLabel = $localize`:@@firstPage:First page`;
	intl.lastPageLabel = $localize`:@@lastPage:Last page`;
	intl.getRangeLabel = (page, pageSize, length) => {
		if (length === 0 || pageSize === 0) {
			return $localize`:@@zeroOfTotal:0 of ${length}:total: records`;
		}
		const start = page * pageSize + 1;
		const end = Math.min(start + pageSize - 1, length);
		return $localize`:@@rangeOfTotal:${start}:start:–${end}:end: of ${length}:total: records`;
	};
	return intl;
}

@Component({
	selector: 'app-projects',
	imports: [DatePipe, MatButtonModule, MatFormFieldModule, MatIconModule, MatInputModule, MatPaginatorModule, MatProgressBarModule],
	providers: [{ provide: MatPaginatorIntl, useFactory: createPaginatorIntl }],
	templateUrl: './projects.component.html',
	styleUrl: './projects.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ProjectsComponent implements OnInit {
	private readonly http = inject(HttpClient);
	private readonly destroyRef = inject(DestroyRef);
	private request?: Subscription;
	readonly projects = signal<Project[]>([]);
	readonly totalRecords = signal(0);
	readonly pageIndex = signal(0);
	readonly pageSize = signal(10);
	readonly searchTerm = signal('');
	readonly filter = signal('');
	readonly loading = signal(false);
	readonly error = signal(false);

	ngOnInit(): void {
		this.loadPage(0, this.pageSize());
	}

	search(): void {
		const name = this.searchTerm().trim();
		this.searchTerm.set(name);
		this.filter.set(name);
		this.totalRecords.set(0);
		this.projects.set([]);
		this.loadPage(0, this.pageSize());
	}

	clearSearch(): void {
		this.searchTerm.set('');
		this.search();
	}

	changePage(event: PageEvent): void {
		this.loadPage(event.pageIndex, event.pageSize);
	}

	retry(): void {
		this.loadPage(this.pageIndex(), this.pageSize());
	}

	private loadPage(pageIndex: number, size: number): void {
		this.request?.unsubscribe();
		this.pageIndex.set(pageIndex);
		this.pageSize.set(size);
		this.loading.set(true);
		this.error.set(false);

		let params = new HttpParams().set('page', pageIndex + 1).set('size', size);
		const name = this.filter();
		if (name) {
			params = params.set('name', name);
		}

		this.request = this.http.get<ProjectPage>(`${environment.apiBaseUrl}/projects`, { params }).pipe(
			takeUntilDestroyed(this.destroyRef),
		).subscribe({
			next: (result) => {
				const lastPageIndex = Math.max(0, Math.ceil(result.records / size) - 1);
				if (result.records > 0 && pageIndex > lastPageIndex) {
					this.loadPage(lastPageIndex, size);
					return;
				}
				this.projects.set(result.items);
				this.totalRecords.set(result.records);
				this.pageIndex.set(result.records === 0 ? 0 : result.index - 1);
				this.loading.set(false);
			},
			error: () => {
				this.error.set(true);
				this.loading.set(false);
			},
		});
	}
}
