export interface Page<T> {
	pages: number;
	index: number;
	size: number;
	records: number;
	items: T[];
}
