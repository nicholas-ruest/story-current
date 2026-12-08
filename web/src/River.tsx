import type { Passage } from "./types";

interface RiverProps {
  passages: Passage[];
  selectedId: string | null;
  onSelect(id: string): void;
}

export function River({ passages, selectedId, onSelect }: RiverProps) {
  const width = 960;
  const height = 330;
  const step = width / Math.max(passages.length - 1, 1);
  const points = passages.map((passage, index) => ({
    x: index * step,
    y: 278 - passage.momentum * 220,
    passage,
  }));
  const path = points.map((point, index) => `${index === 0 ? "M" : "L"} ${point.x} ${point.y}`).join(" ");
  const fillPath = `${path} L ${width} ${height} L 0 ${height} Z`;

  return (
    <div className="river-shell" aria-label="Story momentum river">
      <svg className="river" viewBox={`-20 0 ${width + 40} ${height}`} role="img" aria-labelledby="river-title river-desc">
        <title id="river-title">Story momentum current</title>
        <desc id="river-desc">Passages flow left to right. Higher points have stronger solver-derived momentum. Amber rings mark predicted attention valleys.</desc>
        <defs>
          <linearGradient id="current-fill" x1="0" x2="0" y1="0" y2="1">
            <stop offset="0" stopColor="#5de4c7" stopOpacity="0.38" />
            <stop offset="1" stopColor="#123f43" stopOpacity="0.03" />
          </linearGradient>
          <filter id="glow"><feGaussianBlur stdDeviation="5" result="b" /><feMerge><feMergeNode in="b" /><feMergeNode in="SourceGraphic" /></feMerge></filter>
        </defs>
        <path d={fillPath} className="river-fill" />
        <path d={path} className="river-line river-line-back" />
        <path d={path} className="river-line" />
        {points.map(({ x, y, passage }, index) => {
          const valley = passage.is_valley;
          const selected = passage.id === selectedId;
          return (
            <g key={passage.id} transform={`translate(${x} ${y})`}>
              {valley && <circle r="20" className="valley-pulse" />}
              <circle r={selected ? 14 : 10} className={`river-node ${selected ? "selected" : ""} ${valley ? "valley" : ""}`} />
              <foreignObject x="-24" y="-24" width="48" height="48">
                <button
                  className="node-hit"
                  aria-label={`Passage ${index + 1}: ${valley ? "possible attention valley" : "steady current"}`}
                  aria-pressed={selected}
                  onClick={() => onSelect(passage.id)}
                />
              </foreignObject>
              <text y="36" textAnchor="middle">{index + 1}</text>
            </g>
          );
        })}
      </svg>
      <div className="river-axis" aria-hidden="true"><span>Opening</span><span>Resolution</span></div>
    </div>
  );
}

