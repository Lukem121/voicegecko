import { useQuery } from '@tanstack/react-query';
import { invoke } from '@tauri-apps/api/core';

const compactNumber = new Intl.NumberFormat(undefined, { notation: 'compact' });

export function useUsageStats() {
  const words = useQuery({
    queryKey: ['local-dictations', 'word-count'],
    queryFn: () => invoke<number>('count_local_dictated_words'),
  });

  return {
    wordsProcessed: words.data == null ? '—' : compactNumber.format(words.data),
    timeSaved: '—',
    wordsPerMinute: '—',
    isLoading: words.isPending,
  };
}
