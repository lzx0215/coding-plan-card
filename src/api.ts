import { invoke } from '@tauri-apps/api/core';
import type { CredentialStatus, CredentialsInput, QuotaSnapshot } from './types';

export function getCredentialStatus(): Promise<CredentialStatus> {
  return invoke<CredentialStatus>('get_credential_status');
}

export function saveBigModelCredentials(input: CredentialsInput): Promise<CredentialStatus> {
  return invoke<CredentialStatus>('save_bigmodel_credentials', { input });
}

export function clearBigModelCredentials(): Promise<CredentialStatus> {
  return invoke<CredentialStatus>('clear_bigmodel_credentials');
}

export function fetchQuotaSnapshot(): Promise<QuotaSnapshot> {
  return invoke<QuotaSnapshot>('fetch_quota_snapshot');
}
