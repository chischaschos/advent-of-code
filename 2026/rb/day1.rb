# input = $stdin.read
# counts = Hash.new {|h,k| h[k] = 0}
#
# for n in input.split("\n").filter{|i| !i.empty?}.map(&:to_i)
#   counts[n] += 1
# end


# Hash.new(0) simpler than block form
# split already splits by whitespace and end of lines and drops empty strings
# tally makes the counts in one call
counts = $stdin.read.split.map(&:to_i).tally
pairs = counts.sort_by {|_, v| v}

# last,first, more idiomatic
# injet 1 returns 1 on empty array vs nil with :* only
p pairs.last(3).map(&:first).inject(1, :*)
p pairs.first(3).map(&:first).inject(1, :*)
