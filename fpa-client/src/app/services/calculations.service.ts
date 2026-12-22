import { inject, Injectable } from '@angular/core';
import { concatMap, forkJoin, from, map, of, toArray } from 'rxjs';
import { AdjustmentsService } from './adjustments.service';
import { BoundariesService, Boundary } from './boundaries.service';
import { FunctionsService } from './functions.service';
import { measureBoundary } from './function-points';

@Injectable({ providedIn: 'root' })
export class CalculationsService {
	private readonly boundaries = inject(BoundariesService);
	private readonly functions = inject(FunctionsService);
	private readonly adjustments = inject(AdjustmentsService);

	boundary(projectId: string, boundary: Boundary) {
		const id = boundary.frontier;
		return forkJoin({
			functions: this.functions.all(projectId, id),
			factors: boundary.use_adjustment_factors ? this.adjustments.factors(projectId, id).pipe(map(page => page.items)) : of([]),
			empiricals: boundary.use_empirical_factors ? this.adjustments.empiricals(projectId, id).pipe(map(page => page.items)) : of([]),
		}).pipe(map(({ functions, factors, empiricals }) => measureBoundary(boundary, functions, factors, empiricals)));
	}

	project(projectId: string) {
		return this.boundaries.all(projectId).pipe(
			concatMap(boundaries => from(boundaries).pipe(concatMap(boundary => this.boundary(projectId, boundary)), toArray())),
		);
	}
}
