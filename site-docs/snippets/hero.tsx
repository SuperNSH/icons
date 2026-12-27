import { View } from "nsh";
import { Icon } from "supernsh-icons";
import { logosRust } from "supernsh-icons-logos";
import { lucideHeart } from "supernsh-icons-lucide";

export function Badges() {
  return (
    <View class="flex-row gap-3 text-foreground">
      <Icon icon={lucideHeart} size={24} color="#4f46e5" label="Like" />
      <Icon icon={logosRust} size={24} label="Rust" />
    </View>
  );
}
