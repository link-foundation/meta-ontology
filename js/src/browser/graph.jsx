import { useMemo, useState } from 'react';
import { Background, Controls, Handle, MarkerType, Position, ReactFlow } from '@xyflow/react';
import '@xyflow/react/dist/style.css';

const edgeColor = '#638984';
const cycleColor = '#e6ae73';

function ConceptNode({ data }) {
  return (
    <div className={`concept-node ${data.active ? 'active' : ''}`}>
      <Handle type="target" position={Position.Left} isConnectable={false} />
      <span className="node-dot" />
      <span title={data.label}>{data.label}</span>
      <Handle type="source" position={Position.Right} isConnectable={false} />
    </div>
  );
}

const nodeTypes = { concept: ConceptNode };

function layout(model, selected, adjacent, limit) {
  const incoming = [];
  const outgoing = [];
  const visible = new Set([selected.id]);
  for (const edge of adjacent) {
    if (visible.has(edge.other) || visible.size > limit) continue;
    visible.add(edge.other);
    (edge.outgoing ? outgoing : incoming).push(edge.other);
  }
  const position = (id, x, y) => ({
    id,
    position: { x, y },
    type: 'concept',
    draggable: false,
    ariaLabel: model.byId.get(id).label,
    data: { label: model.byId.get(id).label, active: selected.id === id },
  });
  const col = (ids, x) => ids.map((id, i) => position(id, x, (i - (ids.length - 1) / 2) * 70));
  const edges = new Map();
  for (const edge of adjacent) {
    if (!visible.has(edge.other)) continue;
    const key = JSON.stringify([edge.from, edge.to]);
    if (edges.has(key)) continue;
    const color = edge.cycle ? cycleColor : edgeColor;
    edges.set(key, {
      id: key,
      source: edge.from,
      target: edge.to,
      type: 'smoothstep',
      markerEnd: { type: MarkerType.ArrowClosed, color },
      style: { stroke: color, strokeWidth: 1.5, strokeDasharray: edge.cycle ? '4 3' : undefined },
      ariaLabel: `${model.byId.get(edge.from).label} to ${model.byId.get(edge.to).label}${edge.cycle ? ', cycle' : ''}`,
      ...(edge.from === edge.to ? { label: 'Self-cycle' } : {}),
    });
  }
  return {
    nodes: [...col(incoming, -320), position(selected.id, 0, 0), ...col(outgoing, 320)],
    edges: [...edges.values()],
  };
}

export function Graph({ model, selected, adjacent, select, direction }) {
  const [limit, setLimit] = useState(10);
  const { nodes, edges } = useMemo(
    () => layout(model, selected, adjacent, limit),
    [model, selected, adjacent, limit],
  );
  const total = new Set(adjacent.map(({ other }) => other).filter((id) => id !== selected.id)).size;
  return (
    <div className="graph-area" aria-label="Concept relationship graph">
      <ReactFlow
        key={`${selected.id}-${limit}-${direction}`}
        nodes={nodes}
        edges={edges}
        nodeTypes={nodeTypes}
        onNodeClick={(_, node) => select(node.id)}
        onKeyDown={(event) => {
          if (event.key === 'Enter' && event.target.dataset.id) select(event.target.dataset.id);
        }}
        fitView
        fitViewOptions={{ padding: 0.18, maxZoom: 1.12 }}
        minZoom={0.12}
        maxZoom={2}
        nodesDraggable={false}
        nodesConnectable={false}
        edgesFocusable={false}
        colorMode="dark"
      >
        <Background gap={23} size={1} color="#354441" />
        <Controls showInteractive={false} />
      </ReactFlow>
      <div className="graph-legend">
        <span>
          <i /> Relationship
        </span>
        <span>
          <i className="cycle-line" /> Cycle
        </span>
        {total > limit && (
          <button className="text-button" onClick={() => setLimit(limit + 10)}>
            Show more ({total - limit})
          </button>
        )}
      </div>
    </div>
  );
}
