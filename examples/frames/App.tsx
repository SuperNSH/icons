import { mount, View, type JSX } from "nsh";
import { RustBeer } from "frames-rust";
import { Icon } from "supernsh-icons";
import { circleFlagsJp } from "supernsh-icons-circle-flags";
import { lineMdBeer, lineMdCheckAll, lineMdHome, lineMdMenu } from "supernsh-icons-line-md";
import { mingcuteLoadingLine } from "supernsh-icons-mingcute";
import { radixIconsPanelBottom } from "supernsh-icons-radix-icons";
import { svgSpinnersPulse } from "supernsh-icons-svg-spinners";

function Cell(props: { column: number; row: number; children: JSX.Element }) {
  return (
    <View class="text-[#e00000]" style={{ position: "absolute", left: 16 + props.column * 80, top: 112 + props.row * 80, width: 64, height: 64 }}>
      {props.children}
    </View>
  );
}

function App() {
  return (
    <View class="flex-1 bg-white">
      <View testID="marker" style={{ position: "absolute", left: 16, top: 80, width: 16, height: 16, backgroundColor: "#ff00ff" }} />
      <Cell column={0} row={0}>
        <Icon icon={lineMdHome} size={64} />
      </Cell>
      <Cell column={1} row={0}>
        <Icon icon={lineMdMenu} size={64} />
      </Cell>
      <Cell column={2} row={0}>
        <Icon icon={lineMdBeer} size={64} />
      </Cell>
      <Cell column={3} row={0}>
        <Icon icon={lineMdCheckAll} size={64} />
      </Cell>
      <Cell column={0} row={1}>
        <Icon icon={circleFlagsJp} size={64} />
      </Cell>
      <Cell column={1} row={1}>
        <Icon icon={svgSpinnersPulse} size={64} />
      </Cell>
      <Cell column={2} row={1}>
        <Icon icon={mingcuteLoadingLine} size={64} />
      </Cell>
      <Cell column={3} row={1}>
        <Icon icon={radixIconsPanelBottom} size={64} />
      </Cell>
      <Cell column={0} row={2}>
        <RustBeer />
      </Cell>
    </View>
  );
}

mount(App);
