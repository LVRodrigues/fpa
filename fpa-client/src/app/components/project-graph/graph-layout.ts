import { GraphGroup, GraphNode, ProjectGraph } from '../../services/project-graph.service';
import { isDataFunction } from '../../services/functions.service';

export const NODE_WIDTH = 250;
export const NODE_HEIGHT = 54;
const CANVAS_WIDTH = 870;
const GROUP_X = 16;
const GROUP_WIDTH = CANVAS_WIDTH - GROUP_X * 2;
const TRANSACTION_X = 42;
const DATA_X = CANVAS_WIDTH - NODE_WIDTH - TRANSACTION_X;
const GROUP_PADDING = 72;
const ROW_HEIGHT = 70;
const GROUP_GAP = 22;

export interface PositionedNode extends GraphNode {
	x: number;
	y: number;
}
export interface PositionedGroup extends GraphGroup {
	y: number;
	height: number;
	nodes: PositionedNode[];
}
export interface PositionedEdge {
	source: string;
	target: string;
	path: string;
	crossBoundary: boolean;
}

export function layoutGraph(graph: ProjectGraph) {
	let y = 16;
	const positions = new Map<string, PositionedNode>();
	const groups: PositionedGroup[] = graph.groups.map(group => {
		const transactions = group.nodes.filter(node => !isDataFunction(node.record));
		const data = group.nodes.filter(node => isDataFunction(node.record));
		const positioned = [
			...transactions.map((node, index) => ({ ...node, x: TRANSACTION_X, y: y + GROUP_PADDING + index * ROW_HEIGHT })),
			...data.map((node, index) => ({ ...node, x: DATA_X, y: y + GROUP_PADDING + index * ROW_HEIGHT })),
		];
		positioned.forEach(node => positions.set(node.record.id, node));
		const height = GROUP_PADDING + Math.max(1, transactions.length, data.length) * ROW_HEIGHT + 8;
		const result = { ...group, y, height, nodes: positioned };
		y += height + GROUP_GAP;
		return result;
	});
	const edges: PositionedEdge[] = graph.edges.flatMap(edge => {
		const source = positions.get(edge.source);
		const target = positions.get(edge.target);
		if (!source || !target) return [];
		const x1 = source.x + NODE_WIDTH;
		const y1 = source.y + NODE_HEIGHT / 2;
		const x2 = target.x;
		const y2 = target.y + NODE_HEIGHT / 2;
		const mid = (x1 + x2) / 2;
		return [{
			...edge,
			path: `M ${x1} ${y1} C ${mid} ${y1}, ${mid} ${y2}, ${x2} ${y2}`,
			crossBoundary: source.boundaryId !== target.boundaryId,
		}];
	});
	return { groups, edges, width: CANVAS_WIDTH, height: Math.max(160, y - GROUP_GAP + 16), groupX: GROUP_X, groupWidth: GROUP_WIDTH };
}
