import { useMutation, useQueryClient } from '@tanstack/react-query';
import { invoke } from '@tauri-apps/api/core';

export const useDeleteDictation = () => {
  const queryClient = useQueryClient();

  const mutation = useMutation({
    mutationFn: async (input: { id: string }) => {
      await invoke('delete_local_dictation', { id: input.id });
      return input;
    },
    onSuccess: () => {

      void queryClient.invalidateQueries({ queryKey: ['local-dictations'] });
    },
  });

  return {
    deleteDictation: mutation.mutateAsync,
    isDeleting: mutation.isPending,
    error: mutation.error,
  };
};
