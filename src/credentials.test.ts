import { describe, expect, it } from 'vitest';
import { credentialsInputFromFormData, hasCompleteCredentials } from './credentials';

describe('hasCompleteCredentials', () => {
  it('requires an API key', () => {
    expect(hasCompleteCredentials({ hasApiKey: true })).toBe(true);
    expect(hasCompleteCredentials({ hasApiKey: false })).toBe(false);
  });
});

describe('credentialsInputFromFormData', () => {
  it('reads apiKey from settings form data', () => {
    const data = new FormData();
    data.set('apiKey', 'sk-test');

    expect(credentialsInputFromFormData(data)).toEqual({ apiKey: 'sk-test' });
  });

  it('uses an empty string when apiKey is missing', () => {
    expect(credentialsInputFromFormData(new FormData())).toEqual({ apiKey: '' });
  });
});
