import type { Component } from "vue";
import { File, FileText, Film, Files, Image, Music, Package } from "lucide-vue-next";

const BY_EXTENSION: [RegExp, Component][] = [
  [/\.(jpe?g|png|gif|webp|heic|avif|bmp|svg)$/i, Image],
  [/\.(mp4|mov|mkv|webm|avi|3gp)$/i, Film],
  [/\.(mp3|wav|ogg|m4a|flac|aac)$/i, Music],
  [/\.(txt|md|pdf|docx?|csv|json|xml|log)$/i, FileText],
  [/\.(apk|aab|zip|rar|7z)$/i, Package],
];

export function dropIcon(paths: string[]): Component {
  const [only] = paths;
  if (paths.length !== 1 || !only) return Files;
  return BY_EXTENSION.find(([pattern]) => pattern.test(only))?.[1] ?? File;
}
