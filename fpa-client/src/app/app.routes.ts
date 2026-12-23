import { Routes } from '@angular/router';
import { ForbiddenComponent } from './components/forbidden/forbidden.component';
import { isAuthenticated } from './guards/auth.guard';
import { ProjectsComponent } from './components/projects/projects.component';
import { Step } from './services/breadcrumb.service';
import { BoundariesComponent } from './components/boundaries/boundaries.component';

export const routes: Routes = [
    { path: '', redirectTo: 'home', pathMatch: 'full' },
    { path: 'home', loadComponent: () => import('./components/home/home.component').then(m => m.HomeComponent), data: { step: Step.NONE, title: 'Start' } },
    { path: 'projects', component: ProjectsComponent, data: { step: Step.PROJECT, title: 'Project' }, canActivate: [isAuthenticated] },
    { path: 'projects/:projectId/boundaries', component: BoundariesComponent, data: { step: Step.BOUNDARY, title: 'Boundary' }, canActivate: [isAuthenticated] },
    { path: 'projects/:projectId/graph', loadComponent: () => import('./components/project-graph/project-graph.component').then(m => m.ProjectGraphComponent), data: { step: Step.BOUNDARY, title: 'Graph' }, canActivate: [isAuthenticated] },
    { path: 'boundaries', redirectTo: 'projects', pathMatch: 'full' },
    { path: 'projects/:projectId/boundaries/:boundaryId/history', loadComponent: () => import('./components/count-history/count-history.component').then(m => m.CountHistoryComponent), data: { step: Step.FUNCTION, title: 'History' }, canActivate: [isAuthenticated] },
    { path: 'projects/:projectId/boundaries/:boundaryId/functions', loadComponent: () => import('./components/functions/functions.component').then(m => m.FunctionsComponent), data: { step: Step.FUNCTION, title: 'Function' }, canActivate: [isAuthenticated] },
    { path: 'functions', redirectTo: 'projects', pathMatch: 'full' },
    { path: 'forbidden', component: ForbiddenComponent },
    { path: '**', redirectTo: 'home' }
];
