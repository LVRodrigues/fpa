import { Routes } from '@angular/router';
import { checkServiceTerms, isAdministrator, isAuthenticated } from './guards/auth.guard';
import { Step } from './services/breadcrumb.service';

export const routes: Routes = [
    { path: '', redirectTo: 'home', pathMatch: 'full' },
    { path: 'privacy', loadComponent: () => import('./components/privacy/privacy.component').then(m => m.PrivacyComponent) },
	{ path: 'terms', loadComponent: () => import('./components/service-terms/service-terms.component').then(m => m.ServiceTermsComponent), canActivate: [isAuthenticated] },
    { path: 'home', canActivate: [checkServiceTerms], loadComponent: () => import('./components/home/home.component').then(m => m.HomeComponent), data: { step: Step.NONE, title: 'Start' } },
    { path: 'users', loadComponent: () => import('./components/users/users.component').then(m => m.UsersComponent), data: { step: Step.NONE, title: 'Users' }, canActivate: [isAdministrator, checkServiceTerms] },
    { path: 'projects', loadComponent: () => import('./components/projects/projects.component').then(m => m.ProjectsComponent), data: { step: Step.PROJECT, title: 'Project' }, canActivate: [isAuthenticated, checkServiceTerms] },
    { path: 'projects/:projectId/boundaries', loadComponent: () => import('./components/boundaries/boundaries.component').then(m => m.BoundariesComponent), data: { step: Step.BOUNDARY, title: 'Boundary' }, canActivate: [isAuthenticated, checkServiceTerms] },
    { path: 'projects/:projectId/graph', loadComponent: () => import('./components/project-graph/project-graph.component').then(m => m.ProjectGraphComponent), data: { step: Step.BOUNDARY, title: 'Graph' }, canActivate: [isAuthenticated, checkServiceTerms] },
    { path: 'boundaries', redirectTo: 'projects', pathMatch: 'full' },
    { path: 'projects/:projectId/boundaries/:boundaryId/history', loadComponent: () => import('./components/count-history/count-history.component').then(m => m.CountHistoryComponent), data: { step: Step.FUNCTION, title: 'History' }, canActivate: [isAuthenticated, checkServiceTerms] },
    { path: 'projects/:projectId/boundaries/:boundaryId/functions', loadComponent: () => import('./components/functions/functions.component').then(m => m.FunctionsComponent), data: { step: Step.FUNCTION, title: 'Function' }, canActivate: [isAuthenticated, checkServiceTerms] },
    { path: 'functions', redirectTo: 'projects', pathMatch: 'full' },
    { path: 'forbidden', loadComponent: () => import('./components/forbidden/forbidden.component').then(m => m.ForbiddenComponent) },
    { path: '**', redirectTo: 'home' }
];
