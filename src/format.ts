import type { QuotaMetric } from './types';

const DATE_TIME_FORMAT = new Intl.DateTimeFormat('zh-CN', {
  year: 'numeric',
  month: '2-digit',
  day: '2-digit',
  hour: '2-digit',
  minute: '2-digit',
  hour12: false,
});

const TIME_FORMAT = new Intl.DateTimeFormat('zh-CN', {
  hour: '2-digit',
  minute: '2-digit',
  hour12: false,
});

export function formatResetTime(metric: QuotaMetric, now = new Date()): string {
  const reset = new Date(metric.nextResetTime);
  if (metric.id === 'five_hour_tokens' && isSameLocalDate(reset, now)) {
    return TIME_FORMAT.format(reset);
  }
  return DATE_TIME_FORMAT.format(reset).replaceAll('/', '-');
}

export function formatFetchedAt(timestamp: number): string {
  return TIME_FORMAT.format(new Date(timestamp));
}

export function usageTone(percentage: number): 'normal' | 'warning' | 'danger' {
  if (percentage >= 90) return 'danger';
  if (percentage >= 75) return 'warning';
  return 'normal';
}

export function metricSubtitle(metric: QuotaMetric): string {
  if (metric.id === 'monthly_mcp' && metric.remaining != null && metric.usage != null) {
    return `剩余 ${metric.remaining} / 总量 ${metric.usage}`;
  }
  return '已使用';
}

function isSameLocalDate(left: Date, right: Date): boolean {
  return (
    left.getFullYear() === right.getFullYear() &&
    left.getMonth() === right.getMonth() &&
    left.getDate() === right.getDate()
  );
}
