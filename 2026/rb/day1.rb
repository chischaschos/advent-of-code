input = $stdin.read

counts = Hash.new {|h,k| h[k] = 0}

for n in input.split("\n").filter{|i| !i.empty?}.map(&:to_i)
  counts[n] += 1
end

pairs = counts.sort_by {|k, v| v}

p pairs[-3..].map{|k,_| k}.inject(:*)
p pairs[..2].map{|k,_| k}.inject(:*)
