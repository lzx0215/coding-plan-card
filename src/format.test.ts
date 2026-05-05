import { describe, expect, it } from 'vitest';
import { formatFetchedAt, formatResetTime, metricSubtitle, usageTone } from './format';
import type { QuotaMetric } from './types';

const fiveHour: QuotaMetric = {
  id: 'five_hour_tokens',
  label: '每5小时使用额度',
  percentage: 1,
  nextResetTime: new Date('2026-05-05T15:49:49+08:00').getTime(),
};

const monthly: QuotaMetric = {
  id: 'monthly_mcp',
  label: 'MCP 每月额度',
  percentage: 0,
  usage: 1000,
  currentValue: 0,
  remaining: 1000,
  nextResetTime: new Date('2026-06-05T10:00:52+08:00').getTime(),
};

describe('formatResetTime', () => {
  it('shows same-day five-hour reset as time only', () => {
    expect(formatResetTime(fiveHour, new Date('2026-05-05T11:05:00+08:00'))).toBe('15:49');
  });

  it('shows monthly reset as date and time', () => {
    expect(formatResetTime(monthly, new Date('2026-05-05T11:05:00+08:00'))).toBe('2026-06-05 10:00');
  });
});

describe('usageTone', () => {
  it('uses normal below 75 percent', () => {
    expect(usageTone(74)).toBe('normal');
  });

  it('uses warning from 75 percent', () => {
    expect(usageTone(75)).toBe('warning');
  });

  it('uses danger from 90 percent', () => {
    expect(usageTone(90)).toBe('danger');
  });
});

describe('metricSubtitle', () => {
  it('shows MCP remaining and total values', () => {
    expect(metricSubtitle(monthly)).toBe('剩余 1000 / 总量 1000');
  });
});

describe('formatFetchedAt', () => {
  it('formats update time', () => {
    expect(formatFetchedAt(new Date('2026-05-05T11:05:41+08:00').getTime())).toBe('11:05');
  });
});
