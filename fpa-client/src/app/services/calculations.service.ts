import { inject, Injectable } from '@angular/core';
import { forkJoin, map, Observable, of, switchMap } from 'rxjs';
import { AdjustmentsService } from './adjustments.service';
import { Boundary } from './boundaries.service';
import { FunctionsService } from './functions.service';
import { BoundaryMeasurement, measureBoundary } from './function-points';
import type { CountType } from './projects.service';
import { CountsService, FrontierCount } from './counts.service';

@Injectable({ providedIn: 'root' })
export class CalculationsService {
	private readonly counts = inject(CountsService);
	private readonly functions = inject(FunctionsService);
	private readonly adjustments = inject(AdjustmentsService);

	boundary(projectId: string, boundary: Boundary, countType: CountType = 'application', count?: FrontierCount): Observable<BoundaryMeasurement> {
		if (!count) return this.counts.list(projectId, boundary.frontier).pipe(switchMap(counts => {
			const selected = counts[0];
			if (!selected) throw new Error('No count available for this boundary');
			return this.boundary(projectId, boundary, selected.count_type, selected);
		}));
		const id = boundary.frontier;
		const measurementBoundary = count ? { ...boundary, use_adjustment_factors: count.use_adjustment_factors, use_empirical_factors: count.use_empirical_factors } : boundary;
		return forkJoin({
			functions: this.functions.all(projectId, id, '', count?.count_id),
			factors: measurementBoundary.use_adjustment_factors ? this.adjustments.factors(projectId, id, count?.count_id).pipe(map(page => page.items)) : of([]),
			empiricals: measurementBoundary.use_empirical_factors ? this.adjustments.empiricals(projectId, id, count?.count_id).pipe(map(page => page.items)) : of([]),
		}).pipe(map(({ functions, factors, empiricals }) => {
			const current = measureBoundary(measurementBoundary, functions, factors, empiricals, count?.count_type ?? countType);
			if (count?.closed_at && count.result) {
				const { functions: measured, ...result } = count.result;
				return { ...current, ...result, count, functions: current.functions.map(item => {
					const saved = measured.find(measurement => measurement.id === item.function.id);
					return saved ? { ...item, derCount: saved.derCount, referenceCount: saved.referenceCount, complexity: saved.complexity, points: saved.points } : item;
				}) };
			}
			return { ...current, count };
		}));
	}

	project(projectId: string, countType?: CountType) {
		return this.counts.project(projectId).pipe(switchMap(sets => {
			const latest = sets.flatMap(set => set.counts).filter(count => !countType || count.count_type === countType)
				.sort((a, b) => b.created_at.localeCompare(a.created_at))[0];
			if (!latest) return of([] as BoundaryMeasurement[]);
			const scope = sets.flatMap(({ boundary, counts }) => {
				const selected = counts.find(count => count.count_type === latest.count_type && count.stage.trim().toLowerCase() === latest.stage.trim().toLowerCase());
				return selected ? [this.boundary(projectId, boundary, selected.count_type, selected)] : [];
			});
			return scope.length ? forkJoin(scope) : of([] as BoundaryMeasurement[]);
		}));
	}
}
