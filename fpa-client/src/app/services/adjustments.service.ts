import { HttpClient } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';
import { environment } from '../../environments/environment';
import { Page } from './page';

export const influences = ['Absent', 'Minimum', 'Moderate', 'Average', 'Significant', 'Strong'] as const;
export type Influence = typeof influences[number];

export const factorLabels = {
	DataCommunications: $localize`:@@factorDataCommunications:Data communications`,
	DistributedDataProcessing: $localize`:@@factorDistributedDataProcessing:Distributed data processing`,
	Performance: $localize`:@@factorPerformance:Performance`,
	HeavilyUsedConfiguration: $localize`:@@factorHeavilyUsedConfiguration:Heavily used configuration`,
	TransactionRate: $localize`:@@factorTransactionRate:Transaction rate`,
	OnlineDataEntry: $localize`:@@factorOnlineDataEntry:Online data entry`,
	EndUserEfficiency: $localize`:@@factorEndUserEfficiency:End-user efficiency`,
	OnlineUpdate: $localize`:@@factorOnlineUpdate:Online update`,
	ComplexProcessing: $localize`:@@factorComplexProcessing:Complex processing`,
	Reusability: $localize`:@@factorReusability:Reusability`,
	InstallationEase: $localize`:@@factorInstallationEase:Installation ease`,
	OperationalEase: $localize`:@@factorOperationalEase:Operational ease`,
	MultipleSites: $localize`:@@factorMultipleSites:Multiple sites`,
	FacilitteChange: $localize`:@@factorFacilitateChange:Facilitate change`,
};
export const empiricalLabels = {
	Productivity: $localize`:@@empiricalProductivity:Productivity`,
	Coordination: $localize`:@@empiricalCoordination:Coordination`,
	Deployment: $localize`:@@empiricalDeployment:Deployment`,
	Planning: $localize`:@@empiricalPlanning:Planning`,
	Testing: $localize`:@@empiricalTesting:Testing`,
};
export const influenceLabels = [
	$localize`:@@influenceAbsent:Absent`,
	$localize`:@@influenceMinimum:Minimum`,
	$localize`:@@influenceModerate:Moderate`,
	$localize`:@@influenceAverage:Average`,
	$localize`:@@influenceSignificant:Significant`,
	$localize`:@@influenceStrong:Strong`,
];

export interface Factor {
	factor: keyof typeof factorLabels;
	influence: Influence;
}
export interface Empirical {
	empirical: keyof typeof empiricalLabels;
	value: number;
}

@Injectable({ providedIn: 'root' })
export class AdjustmentsService {
	private readonly http = inject(HttpClient);

	private url(project: string, boundary: string): string {
		return `${environment.apiBaseUrl}/projects/${encodeURIComponent(project)}/frontiers/${encodeURIComponent(boundary)}`;
	}

	factors(project: string, boundary: string, count?: string) {
		return this.http.get<Page<Factor>>(`${this.url(project, boundary)}/factors`, { params: count ? { count } : {} });
	}

	empiricals(project: string, boundary: string, count?: string) {
		return this.http.get<Page<Empirical>>(`${this.url(project, boundary)}/empiricals`, { params: count ? { count } : {} });
	}

	updateFactor(project: string, boundary: string, factor: Factor, count?: string) {
		return this.http.put<Factor>(`${this.url(project, boundary)}/factors`, factor, { params: count ? { count } : {} });
	}

	updateEmpirical(project: string, boundary: string, empirical: Empirical, count?: string) {
		return this.http.put<Empirical>(`${this.url(project, boundary)}/empiricals`, empirical, { params: count ? { count } : {} });
	}
}
