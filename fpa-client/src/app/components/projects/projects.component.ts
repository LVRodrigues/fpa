import { DatePipe } from '@angular/common';
import { HttpClient, HttpParams } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, inject, OnInit, signal } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MatPaginatorIntl, MatPaginatorModule, PageEvent } from '@angular/material/paginator';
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
	imports: [DatePipe, MatButtonModule, MatPaginatorModule],
	providers: [{ provide: MatPaginatorIntl, useFactory: createPaginatorIntl }],
	templateUrl: './projects.component.html',
	styleUrl: './projects.component.scss',
	changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ProjectsComponent implements OnInit {
	private readonly http = inject(HttpClient);
	readonly projects = signal<Project[]>([]);
	readonly totalRecords = signal(0);
	readonly pageIndex = signal(0);
	readonly pageSize = signal(10);
	readonly loading = signal(false);
	readonly error = signal(false);

	ngOnInit(): void {
		this.loadPage(1, this.pageSize());
	}

	changePage(event: PageEvent): void {
		this.pageSize.set(event.pageSize);
		this.loadPage(event.pageIndex + 1, event.pageSize);
	}

	private loadPage(page: number, size: number): void {
		const params = new HttpParams().set('page', page).set('size', size);
		this.loading.set(true);
		this.error.set(false);

		this.http.get<ProjectPage>(`${environment.apiBaseUrl}/projects`, { params }).subscribe({
			next: (result) => {
				this.projects.set(result.items);
				this.totalRecords.set(result.records);
				this.pageIndex.set(result.index - 1);
				this.loading.set(false);
			},
			error: () => {
				this.error.set(true);
				this.loading.set(false);
			},
		});
	}
}
