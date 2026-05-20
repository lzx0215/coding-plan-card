import type { CredentialStatus, CredentialsInput } from './types';

export function hasCompleteCredentials(status: CredentialStatus): boolean {
  return status.hasApiKey;
}

export function credentialsInputFromFormData(data: FormData): CredentialsInput {
  return {
    apiKey: String(data.get('apiKey') ?? ''),
  };
}
