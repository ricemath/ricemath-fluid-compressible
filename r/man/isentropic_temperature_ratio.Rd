% Made by r/tools/generate.py. Do not edit.
\name{isentropic_temperature_ratio}
\alias{isentropic_temperature_ratio}
\alias{isentropic_temperature_ratio_f32}
\title{isentropic temperature ratio}
\description{Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.}
\usage{
isentropic_temperature_ratio(gamma, mach)
isentropic_temperature_ratio_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 0.}
}
\value{The ratio T0/T, the stagnation temperature over the local temperature (no unit).}
