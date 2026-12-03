import { memo } from "react";
import { Area, AreaChart, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import type { HistoryPoint } from "../../hooks/useLiveMetrics";

interface Series {
  key: keyof Omit<HistoryPoint, "t">;
  label: string;
  color: string;
}

/**
 * Leichtgewichtiges Live-Diagramm. Animationen von Recharts sind deaktiviert,
 * weil sie bei jedem Tick neu laufen und unnötig CPU kosten würden.
 */
export const LiveChart = memo(function LiveChart({
  data, series, unit, max, format,
}: {
  data: HistoryPoint[];
  series: Series[];
  unit?: string;
  max?: number;
  format?: (v: number) => string;
}) {
  const fmt = format ?? ((v: number) => `${v.toFixed(0)}${unit ?? ""}`);
  return (
    <div className="h-40 w-full">
      <ResponsiveContainer>
        <AreaChart data={data} margin={{ top: 4, right: 4, bottom: 0, left: -12 }}>
          <defs>
            {series.map((s) => (
              <linearGradient key={s.key} id={`g-${s.key}`} x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stopColor={s.color} stopOpacity={0.35} />
                <stop offset="100%" stopColor={s.color} stopOpacity={0} />
              </linearGradient>
            ))}
          </defs>
          <XAxis dataKey="t" hide />
          <YAxis
            domain={[0, max ?? "auto"]}
            tick={{ fill: "#5a5a70", fontSize: 10 }}
            tickFormatter={fmt}
            axisLine={false}
            tickLine={false}
            width={56}
          />
          <Tooltip
            contentStyle={{ background: "#14141d", border: "1px solid #ffffff22", borderRadius: 8, fontSize: 12 }}
            labelFormatter={(t) => new Date(Number(t)).toLocaleTimeString("de-DE")}
            formatter={(v, name) => [typeof v === "number" ? fmt(v) : "—", name]}
          />
          {series.map((s) => (
            <Area
              key={s.key}
              type="monotone"
              dataKey={s.key}
              name={s.label}
              stroke={s.color}
              strokeWidth={2}
              fill={`url(#g-${s.key})`}
              isAnimationActive={false}
              connectNulls={false}
              dot={false}
            />
          ))}
        </AreaChart>
      </ResponsiveContainer>
    </div>
  );
});
