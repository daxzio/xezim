-- IEEE 1076-2008 14.7.2: a process has a driver for every signal it assigns, whether or
-- not the assignment is ever executed. Every resolved signal below starts at '0' and is
-- driven to '1' by one process while another one only names it in a branch that is
-- statically never taken, so it resolves to 'X'.
library ieee;
use ieee.std_logic_1164.all;

entity untaken_port is
  port (o : out std_logic := '1');
end entity;
architecture a of untaken_port is
begin
  process begin
    if false then o <= '0'; end if;
    wait;
  end process;
end architecture;

library ieee;
use ieee.std_logic_1164.all;
entity untaken_branch_drivers is end entity;
architecture a of untaken_branch_drivers is
  type rec_t is record x, y : std_logic; end record;
  signal lit, gen, els, late, nest, cas, lop, prc, inner, single : std_logic := '0';
  signal cond, tr : std_logic := '0';
  signal elem, slic, dyn, shft, nul : std_logic_vector(3 downto 0) := "0000";
  signal rec : rec_t := ('0', '0');
  signal dflt : std_logic := '0';
  signal sel  : integer range 0 to 3 := 0;
  constant off : boolean := false;

  procedure drive(signal s : out std_logic; v : std_logic) is
  begin
    if v = '1' then s <= v; else s <= '0'; end if;
  end procedure;
  procedure outer(signal s : out std_logic) is
  begin
    drive(s, '1');
  end procedure;

  function img(v : std_logic_vector) return string is
    variable r : string(1 to v'length);
    variable n : positive := 1;
  begin
    for i in v'range loop
      r(n) := std_logic'image(v(i))(2);
      n := n + 1;
    end loop;
    return r;
  end function;
begin
  -- The branches never taken.
  untaken : process
    variable i : integer := 0;
    procedure local is begin inner <= '1'; end procedure;
  begin
    wait for 5 ns;
    if false then lit <= '1'; end if;
    if true then null; else els <= '1'; end if;
    if true then null; elsif sel = 1 then late <= '1'; end if;
    if off then
      if sel = 2 then nest <= '1'; end if;
      case sel is
        when 0 => cas <= '1';
        when others => null;
      end case;
      for k in 0 to 1 loop lop <= '1'; end loop;
      drive(prc, '1');
      outer(cond);
      local;
      elem(2) <= '1';
      slic(2 downto 1) <= "11";
      dyn(i) <= '1';
      rec.y <= '1';
      nul(0 downto 1) <= "";
      tr <= transport '1' after 3 ns;
      single <= '1';
    end if;
    wait;
  end process;

  live : process begin
    wait for 5 ns;
    lit <= '1'; els <= '1'; late <= '1'; nest <= '1'; cas <= '1'; lop <= '1';
    prc <= '1'; cond <= '1'; inner <= '1'; tr <= '1';
    elem <= "1111"; slic <= "1111"; dyn <= "1111"; nul <= "1111";
    rec <= ('1', '1');
    wait;
  end process;

  -- Decided by the generate parameter.
  g : for k in 0 to 1 generate
    process begin
      wait for 5 ns;
      if k = 1 then gen <= '1'; end if;
      wait;
    end process;
  end generate;

  -- Each iteration drives one element: none is driven twice.
  sh : for k in 0 to 3 generate
    process begin
      wait for 5 ns;
      if k mod 2 = 0 then shft(k) <= '1'; else shft(k) <= 'H'; end if;
      wait;
    end process;
  end generate;

  p : entity work.untaken_port port map (o => dflt);

  process begin
    wait for 20 ns;
    report "lit " & std_logic'image(lit) & " gen " & std_logic'image(gen)
         & " els " & std_logic'image(els) & " late " & std_logic'image(late);
    report "nest " & std_logic'image(nest) & " cas " & std_logic'image(cas)
         & " lop " & std_logic'image(lop) & " tr " & std_logic'image(tr);
    report "prc " & std_logic'image(prc) & " cond " & std_logic'image(cond)
         & " inner " & std_logic'image(inner) & " single " & std_logic'image(single);
    report "elem " & img(elem) & " slic " & img(slic) & " dyn " & img(dyn)
         & " nul " & img(nul) & " shft " & img(shft);
    report "rec " & std_logic'image(rec.x) & std_logic'image(rec.y)
         & " dflt " & std_logic'image(dflt);
    wait;
  end process;
end architecture;
