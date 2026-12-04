import { useEffect, useRef } from 'react';
import cytoscape from 'cytoscape';

const styles = [
  {
    selector: 'node',
    style: {
      label: 'data(label)',
      shape: 'round-rectangle',
      width: 'data(width)',
      height: 28,
      padding: 10,
      'text-valign': 'center',
      'text-halign': 'center',
      'font-size': 13,
      'font-weight': 600,
      color: '#26443a',
      'background-color': '#fafffa',
      'border-color': '#b7cfc2',
      'border-width': 1,
    },
  },
  {
    selector: 'node.focus',
    style: {
      color: '#ffffff',
      'background-color': '#216b52',
      'border-color': '#216b52',
      'font-size': 16,
    },
  },
  {
    selector: 'edge',
    style: {
      width: 1.4,
      'curve-style': 'bezier',
      'target-arrow-shape': 'triangle',
      'target-arrow-color': '#9dafaa',
      'line-color': '#9dafaa',
      opacity: 0.6,
    },
  },
  {
    selector: 'edge.cycle',
    style: {
      width: 2,
      'target-arrow-color': '#268b68',
      'line-color': '#268b68',
      opacity: 0.85,
    },
  },
];

export default function Graph({ view, selected, language, onSelect, all }) {
  const canvas = useRef(null);
  const graph = useRef(null);
  const handler = useRef(onSelect);
  handler.current = onSelect;

  useEffect(() => {
    const instance = cytoscape({
      container: canvas.current,
      style: styles,
      minZoom: 0.2,
      maxZoom: 2,
    });
    instance.on('tap', 'node', (event) => handler.current(event.target.id()));
    graph.current = instance;
    return () => instance.destroy();
  }, []);

  useEffect(() => {
    const instance = graph.current;
    instance.elements().remove();
    instance.add([
      ...view.nodes.map(({ name, label, exponents }) => {
        const title = exponents[language] ?? (label || name);
        return {
          data: { id: name, label: title, width: Math.max(28, Array.from(title).length * 9) },
          classes: name === selected ? 'focus' : '',
        };
      }),
      ...view.edges.map(({ source, target, cycle }) => ({
        data: { source, target },
        classes: cycle ? 'cycle' : '',
      })),
    ]);
    if (all) {
      instance
        .layout({
          name: 'grid',
          avoidOverlap: true,
          padding: 35,
          nodeDimensionsIncludeLabels: true,
        })
        .run();
      return;
    }
    const count = view.nodes.length - 1;
    const radius = Math.max(100, count * 16);
    const center = instance.$id(selected);
    center.position({ x: 0, y: 0 });
    let index = 0;
    for (const node of instance.nodes()) {
      if (node.id() === selected) continue;
      const angle = -Math.PI / 2 + (index++ * 2 * Math.PI) / count;
      node.position({ x: radius * Math.cos(angle), y: radius * Math.sin(angle) });
    }
    instance.fit(40);
    if (instance.zoom() > 1.3) instance.zoom(1.3);
    instance.center();
  }, [view, selected, language, all]);

  return (
    <div
      ref={canvas}
      className="canvas"
      role="img"
      aria-label="Directed concept graph. The concept list and related concepts offer keyboard navigation."
    />
  );
}
