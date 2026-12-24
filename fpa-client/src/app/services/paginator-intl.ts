import { MatPaginatorIntl } from '@angular/material/paginator';

export function createPaginatorIntl(): MatPaginatorIntl {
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
		if (length === 1) {
			return $localize`:@@singleRecord:1 of 1 record`;
		}
		const start = page * pageSize + 1;
		const end = Math.min(start + pageSize - 1, length);
		return $localize`:@@rangeOfTotal:${start}:start:–${end}:end: of ${length}:total: records`;
	};
	return intl;
}
