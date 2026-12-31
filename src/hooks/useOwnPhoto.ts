// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useMutation } from "@tanstack/react-query";
import { type BadPhoto, commands, type Part, type Photo } from "../bindings";
import { toBase64 } from "../lib/file";

const MEGABYTE = 1024 * 1024;

/** A file that can't be used, and why. */
export interface PhotoProblem {
  readonly file: string;
  readonly reason: BadPhoto;
}

interface OpenPhoto {
  readonly file: string;
  readonly content: string;
  readonly photo: Photo;
}

/** The user's own picture, from the file they choose to the part they keep. */
export function useOwnPhoto(largest: number, onCut: (address: string) => void) {
  const opening = useMutation<OpenPhoto, PhotoProblem, File>({
    mutationFn: async (file) => {
      const refuse = (reason: BadPhoto): PhotoProblem => ({ file: file.name, reason });
      // A video can be larger than the memory, so its size comes first.
      if (file.size > largest * MEGABYTE) {
        throw refuse({ heavy: { most: largest } });
      }
      const content = await toBase64(file).catch(() => {
        throw refuse("damaged");
      });
      const photo = await commands.openPhoto(content).catch((reason: BadPhoto) => {
        throw refuse(reason);
      });
      return { file: file.name, content, photo };
    },
  });
  const cutting = useMutation<string, BadPhoto, Part>({
    mutationFn: (part) => commands.cutPhoto(opening.data?.content ?? "", part),
    onSuccess: (address) => {
      onCut(address);
      opening.reset();
    },
  });
  const cutProblem = cutting.error &&
    opening.data && { file: opening.data.file, reason: cutting.error };

  return {
    /** The photo to cut, while its dialog is open. */
    photo: opening.data?.photo,
    isOpening: opening.isPending,
    isCutting: cutting.isPending,
    problem: opening.error ?? cutProblem ?? undefined,
    open: (file: File) => {
      cutting.reset();
      opening.mutate(file);
    },
    cut: cutting.mutate,
    close: () => {
      cutting.reset();
      opening.reset();
    },
  };
}
