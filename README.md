# blendiff

```sh-session
$ cargo run -- dice.blend1 dice.blend
```
<img width="1234" height="887" alt="blendiff" src="https://github.com/user-attachments/assets/e77ae862-2e3a-4a6b-b50e-ed3eb316d050" />

```sh-session
$ cargo run -- --difftool "diff -c" dice.blend1 dice.blend
blend1 ../tumbler/assets/dice.blend`
*** /var/folders/b1/1j9kkk053txc5krqbh0lj5t00000gn/T/.tmpzSeWb1/dice.blend11   Thu Oct 16 10:31:51 2025
--- /var/folders/b1/1j9kkk053txc5krqbh0lj5t00000gn/T/.tmpzSeWb1/dice.blend2    Thu Oct 16 10:31:51 2025
***************
*** 7603,7609 ****
      }
      totcol: int = 1;
      actcol: int = 1;
!     loc: float[3] = [0.0, 0.0, 0.0];
      dloc: float[3] = [0.0, 0.0, 0.0];
      size: float[3] = [1.0, 1.0, 1.0];
      dsize: float[3] = [0.0, 0.0, 0.0];
--- 7603,7609 ----
      }
      totcol: int = 1;
      actcol: int = 1;
!     loc: float[3] = [1.0, 0.0, 3.0];
      dloc: float[3] = [0.0, 0.0, 0.0];
      size: float[3] = [1.0, 1.0, 1.0];
      dsize: float[3] = [0.0, 0.0, 0.0];
```
